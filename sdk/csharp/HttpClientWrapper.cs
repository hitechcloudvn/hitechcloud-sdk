using System.Globalization;
using System.Net;
using System.Net.Http.Headers;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace HiTechCloud.SDK;

/// <summary>
/// Authenticated transport shared by all resources: timeout, bounded retries
/// (429 for any method; 502/503/504 and network errors for GET/HEAD only),
/// lazy password login, a generic second-factor step and one refresh on 401.
/// Values in returned dictionaries are <see cref="JsonElement"/>.
/// </summary>
public class HttpClientWrapper
{
    private static readonly int[] Retryable = { 429, 502, 503, 504 };
    private static readonly Regex TwoFactorKey = new(@"^(mfa|2fa|tfa|twofa|two_?factor|otp|totp)(_?(required|enabled|needed|pending))?$", RegexOptions.IgnoreCase);
    private static readonly Regex TwoFactorFlag = new(@"^(requires?|need|needs)_?(mfa|2fa|tfa|two_?factor|otp|totp)$", RegexOptions.IgnoreCase);
    private static readonly Regex TwoFactorText = new(@"(2fa|mfa|tfa|two[ _-]?factor|\botp\b|totp|authenticator|verification code)", RegexOptions.IgnoreCase);
    private static readonly string[] ChallengeFields = { "mfa_token", "tfa_token", "challenge", "challenge_id", "login_token", "session", "session_id" };

    private readonly HttpClient _httpClient;
    private readonly string _baseUrl;
    private readonly int _maxRetries;
    private readonly SemaphoreSlim _authLock = new(1, 1);
    private string? _token;

    public HttpClientWrapper(string baseUrl, int timeout, int maxRetries, HttpMessageHandler? handler = null)
    {
        _baseUrl = baseUrl.TrimEnd('/');
        _maxRetries = maxRetries;
        _httpClient = handler == null ? new HttpClient() : new HttpClient(handler);
        _httpClient.Timeout = TimeSpan.FromSeconds(timeout);
    }

    public string BaseUrl => _baseUrl;
    public string? Token => _token;
    public string? RefreshToken { get; set; }
    public string? Username { get; set; }
    public string? Password { get; set; }
    public Func<Dictionary<string, object?>, string?>? TwoFactorHandler { get; set; }
    public TimeSpan MaxRetryDelay { get; set; } = TimeSpan.FromSeconds(30);
    /// <summary>Delay function (replaceable in tests).</summary>
    public Func<TimeSpan, Task> Delay { get; set; } = d => Task.Delay(d);

    public void SetToken(string? token) => _token = token;
    public void ClearToken()
    {
        _token = null;
        RefreshToken = null;
    }

    /// <summary>Parse Retry-After (seconds or HTTP date).</summary>
    public static TimeSpan? ParseRetryAfter(string? value)
    {
        if (string.IsNullOrWhiteSpace(value)) return null;
        if (double.TryParse(value.Trim(), NumberStyles.Float, CultureInfo.InvariantCulture, out var secs) && secs >= 0)
            return TimeSpan.FromSeconds(secs);
        if (DateTimeOffset.TryParse(value.Trim(), CultureInfo.InvariantCulture, DateTimeStyles.AssumeUniversal, out var when))
        {
            var d = when - DateTimeOffset.UtcNow;
            return d < TimeSpan.Zero ? TimeSpan.Zero : d;
        }
        return null;
    }

    private TimeSpan Backoff(int attempt)
    {
        var exp = Math.Min(MaxRetryDelay.TotalMilliseconds, 500 * Math.Pow(2, attempt));
        return TimeSpan.FromMilliseconds(exp / 2 + Random.Shared.NextDouble() * exp / 2);
    }

    private sealed record Raw(int Status, Dictionary<string, object?> Data, string? RetryAfter, string? RateLimitReset);

    private static Dictionary<string, object?> Decode(string text)
    {
        if (string.IsNullOrWhiteSpace(text)) return new Dictionary<string, object?>();
        try
        {
            using var doc = JsonDocument.Parse(text);
            if (doc.RootElement.ValueKind == JsonValueKind.Object)
                return doc.RootElement.EnumerateObject().ToDictionary(p => p.Name, p => (object?)p.Value.Clone());
            return new Dictionary<string, object?> { ["data"] = doc.RootElement.Clone() };
        }
        catch (JsonException)
        {
            return new Dictionary<string, object?> { ["data"] = text };
        }
    }

    private async Task<Raw> SendAsync(string method, string path, object? body, Dictionary<string, string>? query, bool useToken)
    {
        var url = _baseUrl + (path.StartsWith('/') ? path : "/" + path);
        if (query is { Count: > 0 })
            url += "?" + string.Join("&", query.Select(kv => $"{Uri.EscapeDataString(kv.Key)}={Uri.EscapeDataString(kv.Value)}"));
        var bearer = useToken ? _token : null;
        var idempotent = method is "GET" or "HEAD" or "OPTIONS";
        for (var attempt = 0; ; attempt++)
        {
            using var request = new HttpRequestMessage(new HttpMethod(method), url);
            request.Headers.Accept.Add(new MediaTypeWithQualityHeaderValue("application/json"));
            request.Headers.TryAddWithoutValidation("User-Agent", HiTechCloudClient.UserAgent);
            if (!string.IsNullOrEmpty(bearer))
                request.Headers.Authorization = new AuthenticationHeaderValue("Bearer", bearer);
            if (body != null)
                request.Content = new StringContent(JsonSerializer.Serialize(body), Encoding.UTF8, "application/json");

            HttpResponseMessage response;
            try
            {
                response = await _httpClient.SendAsync(request).ConfigureAwait(false);
            }
            catch (Exception ex) when (ex is HttpRequestException or TaskCanceledException)
            {
                if (idempotent && attempt < _maxRetries)
                {
                    await Delay(Backoff(attempt)).ConfigureAwait(false);
                    continue;
                }
                var kind = ex is TaskCanceledException ? "Request timed out" : "Network error";
                throw new HiTechCloudException($"{kind}: {method} {path}: {ex.Message}");
            }
            using (response)
            {
                var status = (int)response.StatusCode;
                var text = await response.Content.ReadAsStringAsync().ConfigureAwait(false);
                var retryAfter = response.Headers.TryGetValues("Retry-After", out var ra) ? ra.FirstOrDefault() : null;
                if (Retryable.Contains(status) && attempt < _maxRetries && (status == 429 || idempotent))
                {
                    var delay = ParseRetryAfter(retryAfter) ?? Backoff(attempt);
                    if (delay <= MaxRetryDelay)
                    {
                        await Delay(delay).ConfigureAwait(false);
                        continue;
                    }
                }
                var reset = response.Headers.TryGetValues("X-RateLimit-Reset", out var rr) ? rr.FirstOrDefault() : null;
                return new Raw(status, Decode(text), retryAfter, reset);
            }
        }
    }

    private static string MessageFrom(Dictionary<string, object?> data, int status)
    {
        foreach (var key in new[] { "error", "message", "errors" })
        {
            if (!data.TryGetValue(key, out var v) || v is not JsonElement e) continue;
            if (e.ValueKind == JsonValueKind.String && e.GetString() is { Length: > 0 } s) return s;
            if (e.ValueKind == JsonValueKind.Array && e.GetArrayLength() > 0)
                return string.Join("; ", e.EnumerateArray().Select(x => x.ValueKind == JsonValueKind.String ? x.GetString() : x.GetRawText()));
        }
        return $"HTTP {status}";
    }

    private static Dictionary<string, object?> Unwrap(Raw raw)
    {
        if (raw.Status < 400) return raw.Data;
        var message = MessageFrom(raw.Data, raw.Status);
        switch (raw.Status)
        {
            case 401: throw new AuthenticationException(message, raw.Status, raw.Data);
            case 403: throw new AuthorizationException(message, raw.Status, raw.Data);
            case 404: throw new NotFoundException(message, raw.Status, raw.Data);
            case 400:
            case 422: throw new ValidationException(message, raw.Status, raw.Data);
            case 429:
                var wait = ParseRetryAfter(raw.RetryAfter);
                if (wait == null && ParseRetryAfter(raw.RateLimitReset) is { } reset && reset <= TimeSpan.FromDays(1)) wait = reset;
                throw new RateLimitException(message, raw.Status, raw.Data, wait == null ? 0 : (int)Math.Ceiling(wait.Value.TotalSeconds));
            default:
                if (raw.Status >= 500) throw new ServerException(message, raw.Status, raw.Data);
                throw new HiTechCloudException(message, raw.Status, raw.Data);
        }
    }

    internal static bool IsTwoFactorChallenge(Dictionary<string, object?> data)
    {
        if (data.TryGetValue("token", out var t) && t is JsonElement { ValueKind: JsonValueKind.String } te && !string.IsNullOrEmpty(te.GetString()))
            return false;
        foreach (var (key, value) in data)
        {
            if (!TwoFactorKey.IsMatch(key) && !TwoFactorFlag.IsMatch(key)) continue;
            if (value is JsonElement e && (e.ValueKind is JsonValueKind.False or JsonValueKind.Null || (e.ValueKind == JsonValueKind.Number && e.GetDouble() == 0)))
                continue;
            return true;
        }
        foreach (var key in new[] { "error", "message", "errors" })
        {
            if (!data.TryGetValue(key, out var v) || v is not JsonElement e) continue;
            var items = e.ValueKind == JsonValueKind.Array ? e.EnumerateArray().ToList() : new List<JsonElement> { e };
            if (items.Any(x => x.ValueKind == JsonValueKind.String && TwoFactorText.IsMatch(x.GetString() ?? "")))
                return true;
        }
        return false;
    }

    private Dictionary<string, object?> Store(Dictionary<string, object?> result)
    {
        var token = result.TryGetValue("token", out var t) && t is JsonElement { ValueKind: JsonValueKind.String } te ? te.GetString() : null;
        if (string.IsNullOrEmpty(token))
            throw new AuthenticationException("Response did not contain a token", 200, result);
        string? refresh = null;
        foreach (var key in new[] { "refresh", "refresh_token" })
            if (result.TryGetValue(key, out var r) && r is JsonElement { ValueKind: JsonValueKind.String } re && !string.IsNullOrEmpty(re.GetString()))
            {
                refresh = re.GetString();
                break;
            }
        _token = token;
        RefreshToken = refresh;
        return result;
    }

    /// <summary>POST /login; handles a second-factor step when the server asks for one, then stores the token pair.</summary>
    public async Task<Dictionary<string, object?>> LoginAsync(string username, string password, string? code = null)
    {
        Username = username;
        Password = password;
        var creds = new Dictionary<string, object?> { ["username"] = username, ["password"] = password };
        var raw = await SendAsync("POST", "/login", creds, null, false).ConfigureAwait(false);
        if (IsTwoFactorChallenge(raw.Data))
        {
            code ??= TwoFactorHandler?.Invoke(raw.Data);
            if (string.IsNullOrEmpty(code))
                throw new TwoFactorRequiredException("Two-factor authentication required", raw.Status, raw.Data);
            var second = new Dictionary<string, object?>(creds) { ["code"] = code, ["mfa"] = code };
            foreach (var f in ChallengeFields)
                if (raw.Data.TryGetValue(f, out var v)) second[f] = v;
            raw = await SendAsync("POST", "/login", second, null, false).ConfigureAwait(false);
        }
        return Store(Unwrap(raw));
    }

    /// <summary>POST /token with the stored refresh token.</summary>
    public async Task<Dictionary<string, object?>> RefreshAsync()
    {
        var rt = RefreshToken ?? throw new AuthenticationException("No refresh token available", 401, null);
        var body = new Dictionary<string, object?> { ["refresh_token"] = rt };
        var query = new Dictionary<string, string> { ["refresh_token"] = rt };
        return Store(Unwrap(await SendAsync("POST", "/token", body, query, false).ConfigureAwait(false)));
    }

    /// <summary>Request without authentication (signup, password reset).</summary>
    public async Task<Dictionary<string, object?>> AnonymousAsync(string method, string path, object? body)
        => Unwrap(await SendAsync(method, path, body, null, false).ConfigureAwait(false));

    private async Task<bool> RecoverAsync(string? failed)
    {
        if (failed != null && failed.StartsWith("hbuat_", StringComparison.Ordinal)) return false;
        await _authLock.WaitAsync().ConfigureAwait(false);
        try
        {
            if (_token != null && _token != failed) return true;
            if (RefreshToken != null) await RefreshAsync().ConfigureAwait(false);
            else if (Username != null && Password != null) await LoginAsync(Username, Password).ConfigureAwait(false);
            else return false;
            return true;
        }
        catch (TwoFactorRequiredException)
        {
            throw;
        }
        catch (HiTechCloudException)
        {
            return false;
        }
        finally
        {
            _authLock.Release();
        }
    }

    /// <summary>Authenticated request: lazy login, one refresh + retry on 401. Path has no /api prefix.</summary>
    public async Task<Dictionary<string, object?>> RequestAsync(
        string method, string path, object? body = null, Dictionary<string, string>? queryParams = null)
    {
        if (_token == null && Username != null && Password != null)
            await LoginAsync(Username, Password).ConfigureAwait(false);
        var used = _token;
        var raw = await SendAsync(method, path, body, queryParams, true).ConfigureAwait(false);
        if (raw.Status == (int)HttpStatusCode.Unauthorized && await RecoverAsync(used).ConfigureAwait(false))
            raw = await SendAsync(method, path, body, queryParams, true).ConfigureAwait(false);
        return Unwrap(raw);
    }

    public Task<Dictionary<string, object?>> GetAsync(string path, Dictionary<string, string>? queryParams = null)
        => RequestAsync("GET", path, null, queryParams);

    public Task<Dictionary<string, object?>> PostAsync(string path, object? body = null)
        => RequestAsync("POST", path, body);

    public Task<Dictionary<string, object?>> PutAsync(string path, object? body = null)
        => RequestAsync("PUT", path, body);

    public Task<Dictionary<string, object?>> DeleteAsync(string path, object? body = null)
        => RequestAsync("DELETE", path, body);
}
