namespace HiTechCloud.SDK;

public class HiTechCloudClient
{
    public const string ProductionUrl = "https://api.hitechcloud.vn/api";
    public const string OteUrl = "https://ote.hitechcloud.vn/api";
    public const string LegacyUrl = "https://api.hitechcloud.vn/api";
    public const string VERSION = "2.3.0";
    public const string UserAgent = "hitechcloud-sdk-csharp/" + VERSION;
    public const string EnvApiUrl = "HITECHCLOUD_API_URL";
    public const string EnvToken = "HITECHCLOUD_TOKEN";
    public const string EnvRefreshToken = "HITECHCLOUD_REFRESH_TOKEN";
    public const string EnvUsername = "HITECHCLOUD_USERNAME";
    public const string EnvPassword = "HITECHCLOUD_PASSWORD";

    /// <summary>
    /// Resolve a preset (production, ote, legacy, my) or URL. Null or empty reads
    /// HITECHCLOUD_API_URL, then production. Endpoint paths carry no /api prefix.
    /// </summary>
    public static string ResolveBaseUrl(string? value)
    {
        var raw = string.IsNullOrWhiteSpace(value) ? Env(EnvApiUrl) ?? "production" : value.Trim();
        switch (raw.ToLowerInvariant())
        {
            case "production": return ProductionUrl;
            case "ote": return OteUrl;
            case "legacy":
            case "my": return LegacyUrl;
        }
        if (!raw.StartsWith("http://", StringComparison.OrdinalIgnoreCase) && !raw.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            throw new ArgumentException($"Invalid HiTechCloud base URL \"{raw}\": use production, ote, legacy or an http(s) URL");
        return raw.TrimEnd('/');
    }

    private static string? Env(string name)
    {
        var v = Environment.GetEnvironmentVariable(name);
        return string.IsNullOrWhiteSpace(v) ? null : v.Trim();
    }

    private readonly HttpClientWrapper _http;

    public Resources.Auth Auth { get; }
    public Resources.Users Users { get; }
    public Resources.Affiliate Affiliate { get; }
    public Resources.Billing Billing { get; }
    public Resources.Support Support { get; }
    public Resources.Contacts Contacts { get; }
    public Resources.Domains Domains { get; }
    public Resources.DnsManage DnsManage { get; }
    public Resources.Ssl Ssl { get; }
    public Resources.Services Services { get; }
    public Resources.Cart Cart { get; }
    public Resources.Dns Dns { get; }
    public Resources.Notifications Notifications { get; }
    public Resources.Virtualizor Virtualizor { get; }
    public Resources.CloudGpu CloudGpu { get; }
    public Resources.CloudService CloudService { get; }
    public Resources.NetworkServices NetworkServices { get; }
    public Resources.ServiceStatus ServiceStatus { get; }
    public Resources.BareMetal BareMetal { get; }
    public Resources.Collocation Collocation { get; }
    public Resources.Vcloudstack Vcloudstack { get; }
    public Resources.Hosting Hosting { get; }
    public Resources.LocationV2 LocationV2 { get; }
    public Resources.CloudInstance CloudInstance { get; }
    public Resources.CloudVm CloudVm { get; }
    public Resources.AffiliatesAdvanced AffiliatesAdvanced { get; }
    public Resources.AiFactory AiFactory { get; }
    public Resources.PasskeyV2 PasskeyV2 { get; }
    public Resources.EmailMfaV2 EmailMfaV2 { get; }
    public Resources.Vneidekyc Vneidekyc { get; }
    public Resources.WillExpired WillExpired { get; }
    public Resources.UrlShortener UrlShortener { get; }
    public Resources.ProxmoxBackup ProxmoxBackup { get; }
    public Resources.CephS3 CephS3 { get; }
    public Resources.Pmg Pmg { get; }
    public Resources.Proxmox Proxmox { get; }
    public Resources.Ipam Ipam { get; }
    public Resources.Partner Partner { get; }

    /// <param name="token">Personal access token hbuat_... (recommended) or JWT; null reads HITECHCLOUD_TOKEN.</param>
    /// <param name="baseUrl">Preset or URL; null reads HITECHCLOUD_API_URL, then production.</param>
    public HiTechCloudClient(string? token = null, string? baseUrl = null,
        bool sandbox = false, int timeout = 30, int maxRetries = 3, HttpMessageHandler? handler = null)
    {
        var url = sandbox ? OteUrl : ResolveBaseUrl(baseUrl);
        _http = new HttpClientWrapper(url, timeout, maxRetries, handler);

        token ??= Env(EnvToken);
        _http.SetToken(token);
        _http.RefreshToken = Env(EnvRefreshToken);
        if (token == null)
        {
            _http.Username = Env(EnvUsername);
            var pw = Environment.GetEnvironmentVariable(EnvPassword);
            _http.Password = string.IsNullOrEmpty(pw) ? null : pw;
        }

        Auth = new Resources.Auth(_http);
        Users = new Resources.Users(_http);
        Affiliate = new Resources.Affiliate(_http);
        Billing = new Resources.Billing(_http);
        Support = new Resources.Support(_http);
        Contacts = new Resources.Contacts(_http);
        Domains = new Resources.Domains(_http);
        DnsManage = new Resources.DnsManage(_http);
        Ssl = new Resources.Ssl(_http);
        Services = new Resources.Services(_http);
        Cart = new Resources.Cart(_http);
        Dns = new Resources.Dns(_http);
        Notifications = new Resources.Notifications(_http);
        Virtualizor = new Resources.Virtualizor(_http);
        CloudGpu = new Resources.CloudGpu(_http);
        CloudService = new Resources.CloudService(_http);
        NetworkServices = new Resources.NetworkServices(_http);
        ServiceStatus = new Resources.ServiceStatus(_http);
        BareMetal = new Resources.BareMetal(_http);
        Collocation = new Resources.Collocation(_http);
        Vcloudstack = new Resources.Vcloudstack(_http);
        Hosting = new Resources.Hosting(_http);
        LocationV2 = new Resources.LocationV2(_http);
        CloudInstance = new Resources.CloudInstance(_http);
        CloudVm = new Resources.CloudVm(_http);
        AffiliatesAdvanced = new Resources.AffiliatesAdvanced(_http);
        AiFactory = new Resources.AiFactory(_http);
        PasskeyV2 = new Resources.PasskeyV2(_http);
        EmailMfaV2 = new Resources.EmailMfaV2(_http);
        Vneidekyc = new Resources.Vneidekyc(_http);
        WillExpired = new Resources.WillExpired(_http);
        UrlShortener = new Resources.UrlShortener(_http);
        ProxmoxBackup = new Resources.ProxmoxBackup(_http);
        CephS3 = new Resources.CephS3(_http);
        Pmg = new Resources.Pmg(_http);
        Proxmox = new Resources.Proxmox(_http);
        Ipam = new Resources.Ipam(_http);
        Partner = new Resources.Partner(_http);
    }

    /// <summary>Underlying transport (token, refresh token, two-factor handler, retry settings).</summary>
    public HttpClientWrapper Http => _http;

    /// <summary>POST /login (with an optional second-factor code) and store the token pair.</summary>
    public Task<Dictionary<string, object?>> LoginAsync(string email, string password, string? code = null)
        => _http.LoginAsync(email, password, code);

    /// <summary>POST /token now (done automatically on 401).</summary>
    public Task<Dictionary<string, object?>> RefreshAsync() => _http.RefreshAsync();

    /// <summary>POST /logout and clear stored tokens, even on error.</summary>
    public async Task<Dictionary<string, object?>> LogoutAsync()
    {
        try
        {
            return await _http.PostAsync("/logout");
        }
        finally
        {
            _http.ClearToken();
            _http.Username = null;
            _http.Password = null;
        }
    }

    /// <summary>Call any endpoint; path has no /api prefix.</summary>
    public Task<Dictionary<string, object?>> RequestAsync(string method, string path, object? body = null, Dictionary<string, string>? query = null)
        => _http.RequestAsync(method, path, body, query);
}
