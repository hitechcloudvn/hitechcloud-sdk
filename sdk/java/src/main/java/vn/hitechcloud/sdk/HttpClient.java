package vn.hitechcloud.sdk;

import com.google.gson.Gson;
import com.google.gson.JsonParseException;
import com.google.gson.reflect.TypeToken;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.lang.reflect.Type;
import java.net.HttpURLConnection;
import java.net.SocketTimeoutException;
import java.net.URI;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.util.Arrays;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ThreadLocalRandom;
import java.util.regex.Pattern;

/**
 * Authenticated transport shared by all resources: timeout, bounded retries
 * (429 for any method; 502/503/504 and network errors for GET/HEAD only),
 * lazy password login, a generic second-factor step and one refresh on 401.
 */
public class HttpClient {
    private static final List<Integer> RETRYABLE = Arrays.asList(429, 502, 503, 504);
    private static final Pattern TWO_FACTOR_KEY =
        Pattern.compile("(?i)^(mfa|2fa|tfa|twofa|two_?factor|otp|totp)(_?(required|enabled|needed|pending))?$");
    private static final Pattern TWO_FACTOR_FLAG = Pattern.compile("(?i)^(requires?|need|needs)_?(mfa|2fa|tfa|two_?factor|otp|totp)$");
    private static final Pattern TWO_FACTOR_TEXT =
        Pattern.compile("(?i)(2fa|mfa|tfa|two[ _-]?factor|\\botp\\b|totp|authenticator|verification code)");
    private static final String[] CHALLENGE_FIELDS =
        {"mfa_token", "tfa_token", "challenge", "challenge_id", "login_token", "session", "session_id"};
    private static final Type MAP_TYPE = new TypeToken<Map<String, Object>>() { }.getType();

    /** Supplies a second-factor code for a server challenge. */
    public interface TwoFactorHandler {
        String code(Map<String, Object> challenge);
    }

    private final String baseUrl;
    private final int timeout;
    private final int maxRetries;
    private final Gson gson = new Gson();
    private long maxRetryDelayMs = 30_000;
    private String token;
    private String refreshToken;
    private String username;
    private String password;
    private TwoFactorHandler twoFactorHandler;

    public HttpClient(String baseUrl, int timeout, int maxRetries) {
        this.baseUrl = HiTechCloudClient.trimTrailingSlashes(baseUrl);
        this.timeout = timeout;
        this.maxRetries = maxRetries;
    }

    public String getBaseUrl() { return baseUrl; }
    public synchronized String getToken() { return token; }
    public synchronized String getRefreshToken() { return refreshToken; }
    public synchronized void setToken(String token) { this.token = token; }
    public synchronized void setRefreshToken(String refreshToken) { this.refreshToken = refreshToken; }
    public synchronized void clearToken() { this.token = null; this.refreshToken = null; }
    public synchronized void setCredentials(String username, String password) { this.username = username; this.password = password; }
    public void setTwoFactorHandler(TwoFactorHandler handler) { this.twoFactorHandler = handler; }
    public void setMaxRetryDelayMs(long ms) { this.maxRetryDelayMs = ms; }

    /** Parse Retry-After (seconds or HTTP date) into milliseconds, or -1. */
    public static long parseRetryAfter(String value) {
        if (value == null || value.trim().isEmpty()) return -1;
        String v = value.trim();
        try {
            return (long) (Double.parseDouble(v) * 1000);
        } catch (NumberFormatException ignored) {
            // not a number, try an HTTP date
        }
        try {
            ZonedDateTime when = ZonedDateTime.parse(v, DateTimeFormatter.RFC_1123_DATE_TIME);
            return Math.max(0, when.toInstant().toEpochMilli() - System.currentTimeMillis());
        } catch (RuntimeException e) {
            return -1;
        }
    }

    private long backoffMs(int attempt) {
        double exp = Math.min(maxRetryDelayMs, 500 * Math.pow(2, attempt));
        return (long) (exp / 2 + ThreadLocalRandom.current().nextDouble() * exp / 2);
    }

    private static void sleep(long ms) {
        try {
            Thread.sleep(ms);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            throw new HiTechCloudException("Interrupted while waiting to retry", 0, null);
        }
    }

    private static final class Raw {
        final int status;
        final Map<String, Object> data;
        final String retryAfter;
        final String rateLimitReset;

        Raw(int status, Map<String, Object> data, String retryAfter, String rateLimitReset) {
            this.status = status;
            this.data = data;
            this.retryAfter = retryAfter;
            this.rateLimitReset = rateLimitReset;
        }
    }

    private Map<String, Object> decode(String text) {
        if (text == null || text.trim().isEmpty()) return new LinkedHashMap<>();
        try {
            Object parsed = gson.fromJson(text, Object.class);
            if (parsed instanceof Map) return gson.fromJson(text, MAP_TYPE);
            Map<String, Object> wrapped = new LinkedHashMap<>();
            wrapped.put("data", parsed);
            return wrapped;
        } catch (JsonParseException e) {
            Map<String, Object> wrapped = new LinkedHashMap<>();
            wrapped.put("data", text);
            return wrapped;
        }
    }

    private static String readAll(InputStream is) throws IOException {
        if (is == null) return "";
        try (InputStream in = is) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
            return out.toString(StandardCharsets.UTF_8);
        }
    }

    /** One logical request with retries. useToken=false sends no Authorization header. */
    private Raw send(String method, String path, Object body, Map<String, String> params, boolean useToken) {
        StringBuilder url = new StringBuilder(baseUrl).append(path.startsWith("/") ? path : "/" + path);
        if (params != null && !params.isEmpty()) {
            char sep = '?';
            for (Map.Entry<String, String> e : params.entrySet()) {
                if (e.getValue() == null) continue;
                url.append(sep).append(URLEncoder.encode(e.getKey(), StandardCharsets.UTF_8))
                    .append('=').append(URLEncoder.encode(e.getValue(), StandardCharsets.UTF_8));
                sep = '&';
            }
        }
        String bearer = useToken ? getToken() : null;
        boolean idempotent = "GET".equals(method) || "HEAD".equals(method) || "OPTIONS".equals(method);
        for (int attempt = 0; ; attempt++) {
            HttpURLConnection conn = null;
            try {
                conn = (HttpURLConnection) URI.create(url.toString()).toURL().openConnection();
                conn.setRequestMethod(method);
                conn.setConnectTimeout(timeout * 1000);
                conn.setReadTimeout(timeout * 1000);
                conn.setRequestProperty("Accept", "application/json");
                conn.setRequestProperty("User-Agent", HiTechCloudClient.USER_AGENT);
                if (bearer != null && !bearer.isEmpty()) conn.setRequestProperty("Authorization", "Bearer " + bearer);
                if (body != null) {
                    conn.setDoOutput(true);
                    conn.setRequestProperty("Content-Type", "application/json");
                    try (OutputStream os = conn.getOutputStream()) {
                        os.write(gson.toJson(body).getBytes(StandardCharsets.UTF_8));
                    }
                }
                int status = conn.getResponseCode();
                String text = readAll(status >= 400 ? conn.getErrorStream() : conn.getInputStream());
                String retryAfter = conn.getHeaderField("Retry-After");
                if (RETRYABLE.contains(status) && attempt < maxRetries && (status == 429 || idempotent)) {
                    long delay = parseRetryAfter(retryAfter);
                    if (delay < 0) delay = backoffMs(attempt);
                    if (delay <= maxRetryDelayMs) {
                        sleep(delay);
                        continue;
                    }
                }
                return new Raw(status, decode(text), retryAfter, conn.getHeaderField("X-RateLimit-Reset"));
            } catch (IOException e) {
                if (idempotent && attempt < maxRetries) {
                    sleep(backoffMs(attempt));
                    continue;
                }
                String kind = e instanceof SocketTimeoutException ? "Request timed out" : "Network error";
                throw new HiTechCloudException(kind + ": " + method + " " + path + ": " + e.getMessage(), 0, null);
            } finally {
                if (conn != null) conn.disconnect();
            }
        }
    }

    private static String messageFrom(Map<String, Object> data, int status) {
        if (data != null) {
            for (String key : new String[] {"error", "message", "errors"}) {
                Object v = data.get(key);
                if (v instanceof String && !((String) v).isEmpty()) return (String) v;
                if (v instanceof List && !((List<?>) v).isEmpty()) {
                    StringBuilder sb = new StringBuilder();
                    for (Object item : (List<?>) v) {
                        if (sb.length() > 0) sb.append("; ");
                        sb.append(item);
                    }
                    return sb.toString();
                }
            }
        }
        return "HTTP " + status;
    }

    private static Map<String, Object> unwrap(Raw raw) {
        int status = raw.status;
        if (status < 400) return raw.data;
        String message = messageFrom(raw.data, status);
        switch (status) {
            case 401: return throwIt(new AuthenticationException(message, status, raw.data));
            case 403: return throwIt(new AuthorizationException(message, status, raw.data));
            case 404: return throwIt(new NotFoundException(message, status, raw.data));
            case 400:
            case 422: return throwIt(new ValidationException(message, status, raw.data));
            case 429: {
                long ms = parseRetryAfter(raw.retryAfter);
                if (ms < 0) {
                    long reset = parseRetryAfter(raw.rateLimitReset);
                    ms = reset >= 0 && reset <= 86_400_000L ? reset : -1;
                }
                return throwIt(new RateLimitException(message, status, raw.data, ms < 0 ? 0 : (int) Math.ceil(ms / 1000.0)));
            }
            default:
                if (status >= 500) return throwIt(new ServerException(message, status, raw.data));
                return throwIt(new HiTechCloudException(message, status, raw.data));
        }
    }

    private static Map<String, Object> throwIt(HiTechCloudException e) {
        throw e;
    }

    static boolean isTwoFactorChallenge(Map<String, Object> body) {
        if (body == null) return false;
        Object token = body.get("token");
        if (token instanceof String && !((String) token).isEmpty()) return false;
        for (Map.Entry<String, Object> e : body.entrySet()) {
            Object v = e.getValue();
            boolean truthy = v != null && !Boolean.FALSE.equals(v) && !(v instanceof Number && ((Number) v).doubleValue() == 0);
            if (truthy && (TWO_FACTOR_KEY.matcher(e.getKey()).matches() || TWO_FACTOR_FLAG.matcher(e.getKey()).matches())) {
                return true;
            }
        }
        for (String key : new String[] {"error", "message", "errors"}) {
            Object v = body.get(key);
            List<?> items = v instanceof List ? (List<?>) v : Arrays.asList(v);
            for (Object item : items) {
                if (item instanceof String && TWO_FACTOR_TEXT.matcher((String) item).find()) return true;
            }
        }
        return false;
    }

    private synchronized Map<String, Object> store(Map<String, Object> result) {
        Object t = result.get("token");
        if (!(t instanceof String) || ((String) t).isEmpty()) {
            throw new AuthenticationException("Response did not contain a token", 200, result);
        }
        Object r = result.containsKey("refresh") ? result.get("refresh") : result.get("refresh_token");
        this.token = (String) t;
        this.refreshToken = r instanceof String && !((String) r).isEmpty() ? (String) r : null;
        return result;
    }

    /** POST /login; handles a second-factor step when the server asks for one, then stores the token pair. */
    public Map<String, Object> login(String username, String password, String code) {
        setCredentials(username, password);
        Map<String, Object> creds = new LinkedHashMap<>();
        creds.put("username", username);
        creds.put("password", password);
        Raw raw = send("POST", "/login", creds, null, false);
        if (isTwoFactorChallenge(raw.data)) {
            String otp = code;
            if ((otp == null || otp.isEmpty()) && twoFactorHandler != null) otp = twoFactorHandler.code(raw.data);
            if (otp == null || otp.isEmpty()) {
                throw new TwoFactorRequiredException("Two-factor authentication required", raw.status, raw.data);
            }
            Map<String, Object> second = new LinkedHashMap<>(creds);
            second.put("code", otp);
            second.put("mfa", otp);
            for (String f : CHALLENGE_FIELDS) {
                if (raw.data.containsKey(f)) second.put(f, raw.data.get(f));
            }
            raw = send("POST", "/login", second, null, false);
        }
        return store(unwrap(raw));
    }

    /** POST /token with the stored refresh token; stores the new pair. */
    public Map<String, Object> refresh() {
        String rt = getRefreshToken();
        if (rt == null) throw new AuthenticationException("No refresh token available", 401, null);
        Map<String, String> q = new HashMap<>();
        q.put("refresh_token", rt);
        Map<String, Object> body = new LinkedHashMap<>();
        body.put("refresh_token", rt);
        return store(unwrap(send("POST", "/token", body, q, false)));
    }

    /** Send without authentication (login-like endpoints). */
    public Map<String, Object> requestAnonymous(String method, String path, Object body) {
        return unwrap(send(method, path, body, null, false));
    }

    private boolean recover(String failed) {
        if (failed != null && failed.startsWith("hbuat_")) return false;
        try {
            if (getRefreshToken() != null) {
                refresh();
                return true;
            }
            String u;
            String p;
            synchronized (this) {
                u = username;
                p = password;
            }
            if (u != null && p != null) {
                login(u, p, null);
                return true;
            }
        } catch (TwoFactorRequiredException e) {
            throw e;
        } catch (HiTechCloudException e) {
            return false;
        }
        return false;
    }

    /** Authenticated request: lazy login, one refresh + retry on 401. Path has no /api prefix. */
    public Map<String, Object> request(String method, String path, Object body, Map<String, String> params) throws HiTechCloudException {
        String u;
        String p;
        synchronized (this) {
            u = username;
            p = password;
        }
        if (getToken() == null && u != null && p != null) login(u, p, null);
        String used = getToken();
        Raw raw = send(method, path, body, params, true);
        if (raw.status == 401 && recover(used)) raw = send(method, path, body, params, true);
        return unwrap(raw);
    }

    public Map<String, Object> get(String path, Map<String, String> params) throws HiTechCloudException {
        return request("GET", path, null, params);
    }

    public Map<String, Object> get(String path) throws HiTechCloudException {
        return request("GET", path, null, null);
    }

    public Map<String, Object> post(String path, Object body) throws HiTechCloudException {
        return request("POST", path, body, null);
    }

    public Map<String, Object> put(String path, Object body) throws HiTechCloudException {
        return request("PUT", path, body, null);
    }

    public Map<String, Object> delete(String path) throws HiTechCloudException {
        return request("DELETE", path, null, null);
    }
}
