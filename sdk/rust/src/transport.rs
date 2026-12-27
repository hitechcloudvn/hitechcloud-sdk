//! Authenticated HTTP transport shared by every resource: timeout, bounded retries
//! (429 for any method; 502/503/504 and network errors for GET/HEAD/OPTIONS only),
//! lazy password login, one refresh on 401, two-factor step.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::{HeaderMap, ACCEPT, RETRY_AFTER, USER_AGENT};
use reqwest::Method;
use serde_json::{json, Map, Value};

use crate::config::{Settings, TwoFactorHandler};
use crate::error::{ApiError, Error, ErrorKind, Result};

/// Keys of a login challenge that are echoed back with the second-factor code.
const CHALLENGE_KEYS: [&str; 7] = [
    "mfa_token",
    "tfa_token",
    "challenge",
    "challenge_id",
    "login_token",
    "session",
    "session_id",
];

#[derive(Default)]
struct AuthState {
    token: String,
    refresh_token: String,
    username: String,
    password: String,
}

/// Which bearer token a request carries.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Auth {
    /// The stored token, if any.
    Stored,
    /// No `Authorization`, but the body carries credentials (login, refresh, signup).
    Credentials,
}

pub(crate) struct RawResponse {
    status: u16,
    headers: HeaderMap,
    body: String,
    data: Value,
}

pub(crate) struct Transport {
    pub(crate) base_url: String,
    /// `false` for `http://` URLs to non-loopback hosts: no credential is sent there.
    secure: bool,
    http: reqwest::Client,
    user_agent: String,
    max_retries: u32,
    base_delay: Duration,
    max_retry_delay: Duration,
    two_factor: Option<TwoFactorHandler>,
    state: Mutex<AuthState>,
    seed: AtomicU64,
}

impl Transport {
    pub(crate) fn new(s: Settings) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        Self {
            secure: crate::config::allows_credentials(&s.base_url),
            base_url: s.base_url,
            http: s.http,
            user_agent: s.user_agent,
            max_retries: s.max_retries,
            base_delay: s.retry_base_delay,
            max_retry_delay: s.max_retry_delay,
            two_factor: s.two_factor,
            state: Mutex::new(AuthState {
                token: s.token,
                refresh_token: s.refresh_token,
                username: s.username,
                password: s.password,
            }),
            seed: AtomicU64::new(seed),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, AuthState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn token(&self) -> String {
        self.lock().token.clone()
    }

    pub(crate) fn refresh_token(&self) -> String {
        self.lock().refresh_token.clone()
    }

    pub(crate) fn set_token(&self, token: String) {
        self.lock().token = token;
    }

    pub(crate) fn clear_tokens(&self) {
        let mut st = self.lock();
        st.token.clear();
        st.refresh_token.clear();
    }

    /// Uniform random number in [0, 1) (xorshift; only used for jitter).
    fn random(&self) -> f64 {
        let mut x = self.seed.load(Ordering::Relaxed);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed.store(x, Ordering::Relaxed);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    fn backoff(&self, attempt: u32) -> Duration {
        let exp = self
            .base_delay
            .saturating_mul(2u32.saturating_pow(attempt.min(30)))
            .min(self.max_retry_delay);
        exp / 2 + exp.mul_f64(self.random() / 2.0)
    }

    async fn send(
        &self,
        method: &Method,
        path: &str,
        body: Option<&Value>,
        query: &[(&str, &str)],
        auth: Auth,
    ) -> Result<RawResponse> {
        let url = format!("{}{}", self.base_url, path);
        let bearer = match auth {
            Auth::Stored => self.token(),
            Auth::Credentials => String::new(),
        };
        if (auth == Auth::Credentials || !bearer.is_empty()) && !self.secure {
            return Err(Error::Config(
                crate::config::INSECURE_URL_MESSAGE.to_string(),
            ));
        }
        let idempotent = matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS);
        let mut attempt = 0u32;
        loop {
            let mut req = self
                .http
                .request(method.clone(), &url)
                .header(ACCEPT, "application/json")
                .header(USER_AGENT, &self.user_agent);
            if !query.is_empty() {
                req = req.query(query);
            }
            if let Some(b) = body {
                req = req.json(b);
            }
            if !bearer.is_empty() {
                req = req.bearer_auth(&bearer);
            }
            let resp = match req.send().await {
                Ok(resp) => resp,
                Err(err) => {
                    if idempotent && attempt < self.max_retries {
                        tokio::time::sleep(self.backoff(attempt)).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(network_error(err));
                }
            };
            let status = resp.status().as_u16();
            let headers = resp.headers().clone();
            let text = resp.text().await.map_err(network_error)?;
            let retryable = matches!(status, 429 | 502 | 503 | 504);
            if retryable && attempt < self.max_retries && (status == 429 || idempotent) {
                let delay = header_delay(&headers, RETRY_AFTER.as_str())
                    .unwrap_or_else(|| self.backoff(attempt));
                if delay <= self.max_retry_delay {
                    tokio::time::sleep(delay).await;
                    attempt += 1;
                    continue;
                }
            }
            let data = decode_object(&text);
            return Ok(RawResponse {
                status,
                headers,
                body: text,
                data,
            });
        }
    }

    /// Sends an authenticated request: logs in lazily when credentials are configured and
    /// refreshes once on 401, then retries the request once.
    pub(crate) async fn call(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        query: &[(&str, &str)],
    ) -> Result<Value> {
        self.ensure_token().await?;
        let used = self.token();
        let mut raw = self
            .send(&method, path, body.as_ref(), query, Auth::Stored)
            .await?;
        if raw.status == 401 && self.recover_auth(&used).await? {
            raw = self
                .send(&method, path, body.as_ref(), query, Auth::Stored)
                .await?;
        }
        unwrap(raw)
    }

    /// Sends a request without `Authorization` (signup, password reset).
    pub(crate) async fn call_anonymous(
        &self,
        method: Method,
        path: &str,
        body: Value,
    ) -> Result<Value> {
        unwrap(
            self.send(&method, path, Some(&body), &[], Auth::Credentials)
                .await?,
        )
    }

    fn store(&self, data: Value) -> Result<Value> {
        let token = str_field(&data, "token");
        if token.is_empty() {
            let body = data.to_string();
            let mut e = ApiError::new(200, data, body, None);
            e.kind = ErrorKind::Other;
            e.message = "response did not contain a token".into();
            return Err(Error::Api(Box::new(e)));
        }
        let mut refresh = str_field(&data, "refresh");
        if refresh.is_empty() {
            refresh = str_field(&data, "refresh_token");
        }
        let mut st = self.lock();
        st.token = token;
        st.refresh_token = refresh;
        drop(st);
        Ok(data)
    }

    /// `POST /login`, with a second-factor step when the server asks for one.
    pub(crate) async fn login(
        &self,
        username: &str,
        password: &str,
        code: Option<&str>,
    ) -> Result<Value> {
        {
            let mut st = self.lock();
            st.username = username.to_string();
            st.password = password.to_string();
        }
        let creds = json!({"username": username, "password": password});
        let first = self
            .send(
                &Method::POST,
                "/login",
                Some(&creds),
                &[],
                Auth::Credentials,
            )
            .await?;
        let mut raw = first;
        if is_two_factor_challenge(&raw.data) {
            let code = match code.map(str::to_string).filter(|c| !c.is_empty()) {
                Some(c) => Some(c),
                None => self
                    .two_factor
                    .as_ref()
                    .and_then(|h| h(&raw.data))
                    .filter(|c| !c.is_empty()),
            };
            let Some(code) = code else {
                let mut e = ApiError::new(raw.status, raw.data, raw.body, None);
                e.message = "two-factor authentication required".into();
                return Err(Error::TwoFactorRequired(Box::new(e)));
            };
            let mut body = Map::new();
            body.insert("username".into(), username.into());
            body.insert("password".into(), password.into());
            body.insert("code".into(), code.clone().into());
            body.insert("mfa".into(), code.into());
            for key in CHALLENGE_KEYS {
                if let Some(v) = raw.data.get(key) {
                    body.insert(key.into(), v.clone());
                }
            }
            raw = self
                .send(
                    &Method::POST,
                    "/login",
                    Some(&Value::Object(body)),
                    &[],
                    Auth::Credentials,
                )
                .await?;
        }
        let data = unwrap(raw)?;
        self.store(data)
    }

    /// `POST /token`: exchanges the refresh token for a new pair.
    pub(crate) async fn refresh(&self) -> Result<Value> {
        let rt = self.refresh_token();
        if rt.is_empty() {
            let mut e = ApiError::new(401, json!({}), String::new(), None);
            e.message = "no refresh token available".into();
            return Err(Error::Api(Box::new(e)));
        }
        let body = json!({"refresh_token": rt});
        let raw = self
            .send(
                &Method::POST,
                "/token",
                Some(&body),
                &[("refresh_token", rt.as_str())],
                Auth::Credentials,
            )
            .await?;
        let data = unwrap(raw)?;
        self.store(data)
    }

    async fn ensure_token(&self) -> Result<()> {
        let (need, u, p) = {
            let st = self.lock();
            (
                st.token.is_empty() && !st.username.is_empty() && !st.password.is_empty(),
                st.username.clone(),
                st.password.clone(),
            )
        };
        if need {
            self.login(&u, &p, None).await?;
        }
        Ok(())
    }

    /// Tries once to get a new token after a 401. `Ok(true)` means: send the request again.
    async fn recover_auth(&self, failed: &str) -> Result<bool> {
        let (rt, u, p) = {
            let st = self.lock();
            if st.token.starts_with("hbuat_") {
                return Ok(false);
            }
            if !st.token.is_empty() && st.token != failed {
                return Ok(true);
            }
            (
                st.refresh_token.clone(),
                st.username.clone(),
                st.password.clone(),
            )
        };
        let result = if !rt.is_empty() {
            self.refresh().await
        } else if !u.is_empty() && !p.is_empty() {
            self.login(&u, &p, None).await
        } else {
            return Ok(false);
        };
        match result {
            Ok(_) => Ok(true),
            // The original 401 is reported when the refresh or login is refused.
            Err(Error::Api(_)) => Ok(false),
            Err(e) => Err(e),
        }
    }
}

fn network_error(err: reqwest::Error) -> Error {
    Error::Network {
        message: err.to_string(),
        timeout: err.is_timeout(),
        source: Some(err),
    }
}

fn str_field(data: &Value, key: &str) -> String {
    data.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn decode_object(text: &str) -> Value {
    if text.trim().is_empty() {
        return Value::Object(Map::new());
    }
    match serde_json::from_str::<Value>(text) {
        Ok(v @ Value::Object(_)) => v,
        Ok(v) => json!({ "data": v }),
        Err(_) => json!({ "data": text }),
    }
}

fn unwrap(raw: RawResponse) -> Result<Value> {
    if raw.status < 400 {
        return Ok(raw.data);
    }
    let retry_after = header_delay(&raw.headers, RETRY_AFTER.as_str())
        .or_else(|| {
            header_delay(&raw.headers, "x-ratelimit-reset")
                .filter(|d| *d <= Duration::from_secs(86_400))
        })
        .map(|d| d.as_secs_f64().ceil() as u64);
    Err(Error::Api(Box::new(ApiError::new(
        raw.status,
        raw.data,
        raw.body,
        retry_after,
    ))))
}

fn header_delay(headers: &HeaderMap, name: &str) -> Option<Duration> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| parse_retry_after(v, SystemTime::now()))
}

/// Parses a `Retry-After` value: delay in seconds, or an HTTP date (IMF-fixdate).
pub fn parse_retry_after(value: &str, now: SystemTime) -> Option<Duration> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if let Ok(secs) = value.parse::<f64>() {
        return (secs.is_finite() && secs >= 0.0).then(|| Duration::from_secs_f64(secs));
    }
    let at = parse_http_date(value)?;
    Some(at.duration_since(now).unwrap_or(Duration::ZERO))
}

/// Parses `Sun, 06 Nov 1994 08:49:37 GMT`.
fn parse_http_date(value: &str) -> Option<SystemTime> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    if parts.len() != 6 || parts[5] != "GMT" {
        return None;
    }
    let day: u64 = parts[1].parse().ok()?;
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = MONTHS.iter().position(|m| *m == parts[2])? as u64 + 1;
    let year: u64 = parts[3].parse().ok()?;
    let hms: Vec<u64> = parts[4]
        .split(':')
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    if hms.len() != 3
        || !(1..=31).contains(&day)
        || year < 1970
        || hms[0] > 23
        || hms[1] > 59
        || hms[2] > 60
    {
        return None;
    }
    // Days from civil date (Howard Hinnant's algorithm), valid for years >= 1970.
    let (y, m) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y / 400;
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hms[0] * 3600 + hms[1] * 60 + hms[2];
    Some(UNIX_EPOCH + Duration::from_secs(secs))
}

/// Percent-encodes one path segment (everything but unreserved characters).
pub(crate) fn segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

const FACTORS: [&str; 8] = [
    "mfa",
    "2fa",
    "tfa",
    "twofa",
    "twofactor",
    "two_factor",
    "otp",
    "totp",
];

fn is_two_factor_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    // mfa, otp_required, two_factor_enabled, 2fapending ...
    let factor_with_state = FACTORS.iter().any(|f| {
        key.strip_prefix(f).is_some_and(|rest| {
            let rest = rest.strip_prefix('_').unwrap_or(rest);
            (rest.is_empty() && !key.ends_with('_'))
                || ["required", "enabled", "needed", "pending"].contains(&rest)
        })
    });
    // requires_mfa, need2fa, needs_otp ...
    let flag = ["requires", "require", "needs", "need"].iter().any(|p| {
        key.strip_prefix(p).is_some_and(|rest| {
            let rest = rest.strip_prefix('_').unwrap_or(rest);
            FACTORS.iter().any(|f| *f != "twofa" && rest == *f)
        })
    });
    factor_with_state || flag
}

fn mentions_two_factor(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    let phrases = [
        "2fa",
        "mfa",
        "tfa",
        "twofactor",
        "two factor",
        "two_factor",
        "two-factor",
        "totp",
        "authenticator",
        "verification code",
    ];
    if phrases.iter().any(|p| t.contains(p)) {
        return true;
    }
    t.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|w| w == "otp")
}

/// Whether a login response asks for a second factor, based on typical flags or messages.
pub(crate) fn is_two_factor_challenge(data: &Value) -> bool {
    let Some(obj) = data.as_object() else {
        return false;
    };
    if obj
        .get("token")
        .and_then(Value::as_str)
        .is_some_and(|t| !t.is_empty())
    {
        return false;
    }
    let flagged = obj.iter().any(|(k, v)| {
        is_two_factor_key(k)
            && match v {
                Value::Null => false,
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
                _ => true,
            }
    });
    if flagged {
        return true;
    }
    ["error", "message", "errors"]
        .iter()
        .any(|key| match obj.get(*key) {
            Some(Value::String(s)) => mentions_two_factor(s),
            Some(Value::Array(items)) => items
                .iter()
                .any(|i| i.as_str().is_some_and(mentions_two_factor)),
            _ => false,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_values() {
        let now = UNIX_EPOCH + Duration::from_secs(784_111_777);
        assert_eq!(parse_retry_after("2", now), Some(Duration::from_secs(2)));
        assert_eq!(
            parse_retry_after("0.5", now),
            Some(Duration::from_millis(500))
        );
        assert_eq!(
            parse_retry_after("Sun, 06 Nov 1994 08:49:47 GMT", now),
            Some(Duration::from_secs(10))
        );
        assert_eq!(
            parse_retry_after("Sun, 06 Nov 1994 08:49:30 GMT", now),
            Some(Duration::ZERO)
        );
        assert_eq!(parse_retry_after("soon", now), None);
        assert_eq!(parse_retry_after("-1", now), None);
    }

    #[test]
    fn two_factor_detection() {
        assert!(is_two_factor_challenge(&json!({"mfa_required": true})));
        assert!(is_two_factor_challenge(&json!({"requires_2fa": 1})));
        assert!(is_two_factor_challenge(&json!({"twoFactor": "totp"})));
        assert!(is_two_factor_challenge(
            &json!({"error": "Enter the OTP code"})
        ));
        assert!(is_two_factor_challenge(
            &json!({"errors": ["Two-factor code required"]})
        ));
        assert!(!is_two_factor_challenge(
            &json!({"token": "jwt", "mfa": true})
        ));
        assert!(!is_two_factor_challenge(&json!({"mfa_required": false})));
        assert!(!is_two_factor_challenge(
            &json!({"error": "Invalid password"})
        ));
        assert!(!is_two_factor_challenge(&json!({"error": "hotpot"})));
    }

    #[test]
    fn path_segments() {
        assert_eq!(segment("example.com"), "example.com");
        assert_eq!(segment("a b/c"), "a%20b%2Fc");
    }
}
