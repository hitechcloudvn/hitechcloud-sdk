//! Base URL presets, environment variables and the client builder.

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use crate::error::{Error, Result};

/// Production User API (default).
pub const PRODUCTION_URL: &str = "https://api.hitechcloud.vn/api";
/// OTE sandbox with sample data.
pub const OTE_URL: &str = "https://ote.hitechcloud.vn/api";
/// Compatibility alias of [`PRODUCTION_URL`] (`my.hitechcloud.vn/api` now redirects there).
pub const LEGACY_URL: &str = "https://api.hitechcloud.vn/api";
/// Version of this crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// `User-Agent` sent with every request.
pub const USER_AGENT: &str = concat!("hitechcloud-sdk-rust/", env!("CARGO_PKG_VERSION"));

/// Base URL or preset name.
pub const ENV_API_URL: &str = "HITECHCLOUD_API_URL";
/// Personal access token (`hbuat_...`) or JWT.
pub const ENV_TOKEN: &str = "HITECHCLOUD_TOKEN";
/// Refresh token from `POST /login`.
pub const ENV_REFRESH_TOKEN: &str = "HITECHCLOUD_REFRESH_TOKEN";
/// Email used for password login when no token is set.
pub const ENV_USERNAME: &str = "HITECHCLOUD_USERNAME";
/// Password used for password login when no token is set.
pub const ENV_PASSWORD: &str = "HITECHCLOUD_PASSWORD";

/// Preset names and their base URLs.
pub const PRESETS: [(&str, &str); 4] = [
    ("production", PRODUCTION_URL),
    ("ote", OTE_URL),
    ("legacy", LEGACY_URL),
    ("my", LEGACY_URL),
];

/// Supplies a second-factor code for the server challenge, or `None` to give up
/// (the login then fails with [`Error::TwoFactorRequired`]).
pub type TwoFactorHandler = Arc<dyn Fn(&Value) -> Option<String> + Send + Sync>;

/// Turns a preset name or URL into a base URL. Empty input falls back to `HITECHCLOUD_API_URL`,
/// then the `production` preset. Endpoint paths carry no `/api` prefix.
pub fn resolve_base_url(value: Option<&str>) -> Result<String> {
    resolve_with(value, &env_var)
}

pub(crate) const INSECURE_URL_MESSAGE: &str =
    "refusing to send credentials over plain http:// to a non-loopback host: use https:// \
     (http:// is accepted only for localhost, 127.0.0.0/8 and ::1)";

/// Whether credentials (token, password, refresh token) may be sent to this base URL:
/// any `https://` URL, or `http://` to a loopback host (localhost, 127.0.0.0/8, ::1).
pub(crate) fn allows_credentials(base_url: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(base_url) else {
        return false;
    };
    match url.scheme() {
        "https" => true,
        "http" => {
            let host = url.host_str().unwrap_or_default();
            let host = host.trim_start_matches('[').trim_end_matches(']');
            if host.eq_ignore_ascii_case("localhost")
                || host.to_ascii_lowercase().ends_with(".localhost")
            {
                return true;
            }
            host.parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
        }
        _ => false,
    }
}

pub(crate) fn env_var(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn resolve_with(value: Option<&str>, env: &dyn Fn(&str) -> Option<String>) -> Result<String> {
    let mut raw = value.map(str::trim).unwrap_or_default().to_string();
    if raw.is_empty() {
        raw = env(ENV_API_URL).unwrap_or_default();
    }
    if raw.is_empty() {
        raw = "production".to_string();
    }
    let lower = raw.to_ascii_lowercase();
    if let Some((_, url)) = PRESETS.iter().find(|(name, _)| *name == lower) {
        return Ok((*url).to_string());
    }
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err(Error::Config(format!(
            "invalid base URL {raw:?}: use a preset (production, ote, legacy) or an http(s) URL"
        )));
    }
    Ok(raw.trim_end_matches('/').to_string())
}

/// Settings resolved by [`ClientBuilder`].
pub(crate) struct Settings {
    pub base_url: String,
    pub token: String,
    pub refresh_token: String,
    pub username: String,
    pub password: String,
    pub two_factor: Option<TwoFactorHandler>,
    pub max_retries: u32,
    pub retry_base_delay: Duration,
    pub max_retry_delay: Duration,
    pub user_agent: String,
    pub http: reqwest::Client,
}

/// Builds a [`HiTechCloud`](crate::HiTechCloud) client.
///
/// Values not set here are read from `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`,
/// `HITECHCLOUD_REFRESH_TOKEN` and, when no token is set, `HITECHCLOUD_USERNAME` /
/// `HITECHCLOUD_PASSWORD` (unless [`ClientBuilder::ignore_env`] is called).
#[derive(Clone, Default)]
#[must_use]
pub struct ClientBuilder {
    base_url: Option<String>,
    token: Option<String>,
    refresh_token: Option<String>,
    credentials: Option<(String, String)>,
    two_factor: Option<TwoFactorHandler>,
    timeout: Option<Duration>,
    max_retries: Option<u32>,
    retry_base_delay: Option<Duration>,
    max_retry_delay: Option<Duration>,
    user_agent: Option<String>,
    http: Option<reqwest::Client>,
    ignore_env: bool,
}

impl std::fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("base_url", &self.base_url)
            .field("token", &self.token.as_ref().map(|_| "***"))
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .finish_non_exhaustive()
    }
}

impl ClientBuilder {
    /// Base URL or preset name (`production`, `ote`, `legacy`, `my`).
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// Uses the OTE sandbox.
    pub fn sandbox(self) -> Self {
        self.base_url(OTE_URL)
    }

    /// Personal access token (`hbuat_...`, recommended; never refreshed) or JWT.
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Refresh token obtained from `POST /login`; used once on `401`.
    pub fn refresh_token(mut self, token: impl Into<String>) -> Self {
        self.refresh_token = Some(token.into());
        self
    }

    /// Email and password; the client logs in lazily on the first call.
    pub fn credentials(mut self, username: impl Into<String>, password: impl Into<String>) -> Self {
        self.credentials = Some((username.into(), password.into()));
        self
    }

    /// Handler that supplies a second-factor code when the server asks for one.
    pub fn two_factor<F>(mut self, handler: F) -> Self
    where
        F: Fn(&Value) -> Option<String> + Send + Sync + 'static,
    {
        self.two_factor = Some(Arc::new(handler));
        self
    }

    /// Per-request timeout (default 30 s). Ignored when [`ClientBuilder::http_client`] is used.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Retry limit (default 3).
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = Some(retries);
        self
    }

    /// First backoff delay; doubled on every attempt, with jitter (default 500 ms).
    pub fn retry_base_delay(mut self, delay: Duration) -> Self {
        self.retry_base_delay = Some(delay);
        self
    }

    /// Longest single wait between retries (default 30 s); longer `Retry-After` values are not
    /// waited for and the error is returned instead.
    pub fn max_retry_delay(mut self, delay: Duration) -> Self {
        self.max_retry_delay = Some(delay);
        self
    }

    /// Suffix appended to the `User-Agent` header.
    pub fn user_agent(mut self, suffix: impl Into<String>) -> Self {
        self.user_agent = Some(suffix.into());
        self
    }

    /// Custom `reqwest::Client` (its own timeout applies).
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http = Some(client);
        self
    }

    /// Does not read any `HITECHCLOUD_*` environment variable.
    pub fn ignore_env(mut self) -> Self {
        self.ignore_env = true;
        self
    }

    /// Builds the async client.
    pub fn build(self) -> Result<crate::HiTechCloud> {
        let settings = if self.ignore_env {
            self.settings(&|_| None)?
        } else {
            self.settings(&env_var)?
        };
        Ok(crate::HiTechCloud::from_settings(settings))
    }

    /// Builds the blocking client (feature `blocking`). Do not call it from inside a Tokio runtime.
    #[cfg(feature = "blocking")]
    pub fn build_blocking(self) -> Result<crate::blocking::HiTechCloud> {
        crate::blocking::HiTechCloud::from_async(self.build()?)
    }

    pub(crate) fn settings(self, env: &dyn Fn(&str) -> Option<String>) -> Result<Settings> {
        let base_url = resolve_with(self.base_url.as_deref(), env)?;
        let token = self
            .token
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .or_else(|| env(ENV_TOKEN))
            .unwrap_or_default();
        let refresh_token = self
            .refresh_token
            .or_else(|| env(ENV_REFRESH_TOKEN))
            .unwrap_or_default();
        let (username, password) = match self.credentials {
            Some(c) => c,
            None if token.is_empty() => (
                env(ENV_USERNAME).unwrap_or_default(),
                env(ENV_PASSWORD).unwrap_or_default(),
            ),
            None => (String::new(), String::new()),
        };
        let has_credentials =
            !token.is_empty() || !refresh_token.is_empty() || !password.is_empty();
        if has_credentials && !allows_credentials(&base_url) {
            return Err(Error::Config(INSECURE_URL_MESSAGE.to_string()));
        }
        let user_agent = match self.user_agent {
            Some(s) if !s.trim().is_empty() => format!("{USER_AGENT} {}", s.trim()),
            _ => USER_AGENT.to_string(),
        };
        let http = match self.http {
            Some(client) => client,
            None => reqwest::Client::builder()
                .timeout(self.timeout.unwrap_or(Duration::from_secs(30)))
                .build()
                .map_err(|e| Error::Config(format!("cannot build HTTP client: {e}")))?,
        };
        Ok(Settings {
            base_url,
            token,
            refresh_token,
            username,
            password,
            two_factor: self.two_factor,
            max_retries: self.max_retries.unwrap_or(3),
            retry_base_delay: self.retry_base_delay.unwrap_or(Duration::from_millis(500)),
            max_retry_delay: self.max_retry_delay.unwrap_or(Duration::from_secs(30)),
            user_agent,
            http,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn presets_and_urls() {
        let none = env_of(&[]);
        assert_eq!(resolve_with(None, &none).unwrap(), PRODUCTION_URL);
        assert_eq!(resolve_with(Some("OTE"), &none).unwrap(), OTE_URL);
        assert_eq!(resolve_with(Some("legacy"), &none).unwrap(), LEGACY_URL);
        assert_eq!(resolve_with(Some("my"), &none).unwrap(), LEGACY_URL);
        assert_eq!(
            resolve_with(Some(" https://example.test/api/ "), &none).unwrap(),
            "https://example.test/api"
        );
        assert!(matches!(
            resolve_with(Some("ftp://x"), &none),
            Err(Error::Config(_))
        ));
        assert_eq!(PRODUCTION_URL, "https://api.hitechcloud.vn/api");
        assert_eq!(OTE_URL, "https://ote.hitechcloud.vn/api");
    }

    #[test]
    fn credentials_need_https_or_loopback() {
        for ok in [
            "https://api.example.test/api",
            "http://localhost:8080",
            "http://LOCALHOST",
            "http://app.localhost/api",
            "http://127.0.0.1:1",
            "http://127.10.20.30",
            "http://[::1]:9000/api",
        ] {
            assert!(allows_credentials(ok), "{ok}");
        }
        for bad in [
            "http://api.example.test/api",
            "http://192.0.2.10/api",
            "http://[2001:db8::1]/api",
            "http://localhost.example.test",
        ] {
            assert!(!allows_credentials(bad), "{bad}");
        }
        let none = env_of(&[]);
        let err = ClientBuilder::default()
            .base_url("http://api.example.test/api")
            .token("hbuat_x")
            .settings(&none)
            .err()
            .expect("plain http with a token is refused");
        assert!(matches!(err, Error::Config(m) if m.contains("https://")));
        assert!(ClientBuilder::default()
            .base_url("http://api.example.test/api")
            .settings(&none)
            .is_ok());
    }

    #[test]
    fn environment_variables() {
        let env = env_of(&[
            (ENV_API_URL, "ote"),
            (ENV_TOKEN, "hbuat_env"),
            (ENV_REFRESH_TOKEN, "r1"),
            (ENV_USERNAME, "user@example.com"),
            (ENV_PASSWORD, "pw"),
        ]);
        let s = ClientBuilder::default().settings(&env).unwrap();
        assert_eq!(s.base_url, OTE_URL);
        assert_eq!(s.token, "hbuat_env");
        assert_eq!(s.refresh_token, "r1");
        assert!(
            s.username.is_empty(),
            "credentials are ignored when a token is set"
        );

        let env = env_of(&[(ENV_USERNAME, "user@example.com"), (ENV_PASSWORD, "pw")]);
        let s = ClientBuilder::default().settings(&env).unwrap();
        assert_eq!(s.base_url, PRODUCTION_URL);
        assert_eq!(
            (s.username.as_str(), s.password.as_str()),
            ("user@example.com", "pw")
        );

        let s = ClientBuilder::default()
            .base_url("production")
            .token("hbuat_set")
            .user_agent("my-app/1.0")
            .settings(&env_of(&[(ENV_API_URL, "ote"), (ENV_TOKEN, "hbuat_env")]))
            .unwrap();
        assert_eq!(s.base_url, PRODUCTION_URL);
        assert_eq!(s.token, "hbuat_set");
        assert_eq!(s.user_agent, format!("{USER_AGENT} my-app/1.0"));
        assert_eq!(s.max_retries, 3);
        assert_eq!(s.max_retry_delay, Duration::from_secs(30));
    }
}
