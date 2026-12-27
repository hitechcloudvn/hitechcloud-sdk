package vn.hitechcloud.sdk;

import vn.hitechcloud.sdk.resources.*;

import java.util.Map;

public class HiTechCloudClient {
    public static final String PRODUCTION_URL = "https://api.hitechcloud.vn/api";
    public static final String OTE_URL = "https://ote.hitechcloud.vn/api";
    public static final String LEGACY_URL = "https://api.hitechcloud.vn/api";
    public static final String VERSION = "2.1.0";
    public static final String USER_AGENT = "hitechcloud-sdk-java/" + VERSION;
    public static final String ENV_API_URL = "HITECHCLOUD_API_URL";
    public static final String ENV_TOKEN = "HITECHCLOUD_TOKEN";
    public static final String ENV_REFRESH_TOKEN = "HITECHCLOUD_REFRESH_TOKEN";
    public static final String ENV_USERNAME = "HITECHCLOUD_USERNAME";
    public static final String ENV_PASSWORD = "HITECHCLOUD_PASSWORD";

    private final HttpClient httpClient;
    private final Auth auth;
    private final Users users;
    private final Affiliate affiliate;
    private final Billing billing;
    private final Support support;
    private final Contacts contacts;
    private final Domains domains;
    private final DnsManage dnsManage;
    private final Ssl ssl;
    private final Services services;
    private final Cart cart;
    private final Dns dns;
    private final Notifications notifications;
    private final Virtualizor virtualizor;
    private final CloudGpu cloudGpu;
    private final CloudService cloudService;
    private final NetworkServices networkServices;
    private final ServiceStatus serviceStatus;
    private final BareMetal bareMetal;
    private final Collocation collocation;
    private final Vcloudstack vcloudstack;
    private final Hosting hosting;
    private final LocationV2 locationV2;
    private final CloudInstance cloudInstance;
    private final CloudVm cloudVm;
    private final AffiliatesAdvanced affiliatesAdvanced;
    private final AiFactory aiFactory;
    private final PasskeyV2 passkeyV2;
    private final EmailMfaV2 emailMfaV2;
    private final Vneidekyc vneidekyc;
    private final WillExpired willExpired;
    private final UrlShortener urlShortener;
    private final ProxmoxBackup proxmoxBackup;
    private final CephS3 cephS3;
    private final Pmg pmg;
    private final Proxmox proxmox;
    private final Ipam ipam;
    private final Partner partner;

    /**
     * Resolve a preset name (production, ote, legacy, my) or URL. Null or empty reads
     * HITECHCLOUD_API_URL, then production. Endpoint paths carry no /api prefix.
     */
    public static String resolveBaseUrl(String value) {
        String raw = value;
        if (raw == null || raw.trim().isEmpty()) raw = System.getenv(ENV_API_URL);
        if (raw == null || raw.trim().isEmpty()) raw = "production";
        raw = raw.trim();
        switch (raw.toLowerCase(java.util.Locale.ROOT)) {
            case "production": return PRODUCTION_URL;
            case "ote": return OTE_URL;
            case "legacy":
            case "my": return LEGACY_URL;
            default:
                if (!raw.matches("(?i)^https?://.*")) {
                    throw new IllegalArgumentException("Invalid HiTechCloud base URL: " + raw + " (use production, ote, legacy or an http(s) URL)");
                }
                return trimTrailingSlashes(raw);
        }
    }

    /** Remove trailing slashes without a regular expression. */
    static String trimTrailingSlashes(String value) {
        int end = value.length();
        while (end > 0 && value.charAt(end - 1) == '/') end--;
        return value.substring(0, end);
    }

    private static String env(String name) {
        String v = System.getenv(name);
        return v == null || v.trim().isEmpty() ? null : v.trim();
    }

    /** Configure everything from HITECHCLOUD_API_URL / HITECHCLOUD_TOKEN (or USERNAME/PASSWORD). */
    public HiTechCloudClient() {
        this(null, null, 30, 3);
    }

    /** @param token personal access token hbuat_... (recommended) or JWT; null reads HITECHCLOUD_TOKEN */
    public HiTechCloudClient(String token) {
        this(token, null, 30, 3);
    }

    /**
     * @param token personal access token or JWT; null reads HITECHCLOUD_TOKEN
     * @param baseUrl preset or URL; null reads HITECHCLOUD_API_URL, then production
     */
    public HiTechCloudClient(String token, String baseUrl, int timeout, int maxRetries) {
        this.httpClient = new HttpClient(resolveBaseUrl(baseUrl), timeout, maxRetries);
        String resolved = token != null ? token : env(ENV_TOKEN);
        this.httpClient.setToken(resolved);
        this.httpClient.setRefreshToken(env(ENV_REFRESH_TOKEN));
        if (resolved == null) {
            String pw = System.getenv(ENV_PASSWORD);
            this.httpClient.setCredentials(env(ENV_USERNAME), pw == null || pw.isEmpty() ? null : pw);
        }

        this.auth = new Auth(httpClient);
        this.users = new Users(httpClient);
        this.affiliate = new Affiliate(httpClient);
        this.billing = new Billing(httpClient);
        this.support = new Support(httpClient);
        this.contacts = new Contacts(httpClient);
        this.domains = new Domains(httpClient);
        this.dnsManage = new DnsManage(httpClient);
        this.ssl = new Ssl(httpClient);
        this.services = new Services(httpClient);
        this.cart = new Cart(httpClient);
        this.dns = new Dns(httpClient);
        this.notifications = new Notifications(httpClient);
        this.virtualizor = new Virtualizor(httpClient);
        this.cloudGpu = new CloudGpu(httpClient);
        this.cloudService = new CloudService(httpClient);
        this.networkServices = new NetworkServices(httpClient);
        this.serviceStatus = new ServiceStatus(httpClient);
        this.bareMetal = new BareMetal(httpClient);
        this.collocation = new Collocation(httpClient);
        this.vcloudstack = new Vcloudstack(httpClient);
        this.hosting = new Hosting(httpClient);
        this.locationV2 = new LocationV2(httpClient);
        this.cloudInstance = new CloudInstance(httpClient);
        this.cloudVm = new CloudVm(httpClient);
        this.affiliatesAdvanced = new AffiliatesAdvanced(httpClient);
        this.aiFactory = new AiFactory(httpClient);
        this.passkeyV2 = new PasskeyV2(httpClient);
        this.emailMfaV2 = new EmailMfaV2(httpClient);
        this.vneidekyc = new Vneidekyc(httpClient);
        this.willExpired = new WillExpired(httpClient);
        this.urlShortener = new UrlShortener(httpClient);
        this.proxmoxBackup = new ProxmoxBackup(httpClient);
        this.cephS3 = new CephS3(httpClient);
        this.pmg = new Pmg(httpClient);
        this.proxmox = new Proxmox(httpClient);
        this.ipam = new Ipam(httpClient);
        this.partner = new Partner(httpClient);
    }

    /** POST /login and store the token pair. */
    public Map<String, Object> login(String email, String password) {
        return httpClient.login(email, password, null);
    }

    /** POST /login with a second-factor code (if the server asks for one). */
    public Map<String, Object> login(String email, String password, String code) {
        return httpClient.login(email, password, code);
    }

    /** Handler asked for a second-factor code when the server requires one. */
    public void setTwoFactorHandler(HttpClient.TwoFactorHandler handler) {
        httpClient.setTwoFactorHandler(handler);
    }

    /** POST /token now (done automatically on 401). */
    public Map<String, Object> refresh() {
        return httpClient.refresh();
    }

    /** POST /logout and clear stored tokens, even on error. */
    public Map<String, Object> logout() {
        try {
            return httpClient.post("/logout", null);
        } finally {
            httpClient.clearToken();
            httpClient.setCredentials(null, null);
        }
    }

    public String getBaseUrl() { return httpClient.getBaseUrl(); }
    public String getToken() { return httpClient.getToken(); }
    public String getRefreshToken() { return httpClient.getRefreshToken(); }

    /** Call any endpoint; path has no /api prefix, e.g. request("GET", "/details", null, null). */
    public Map<String, Object> request(String method, String path, Object body, Map<String, String> params) {
        return httpClient.request(method, path, body, params);
    }

    public Auth auth() { return auth; }
    public Users users() { return users; }
    public Affiliate affiliate() { return affiliate; }
    public Billing billing() { return billing; }
    public Support support() { return support; }
    public Contacts contacts() { return contacts; }
    public Domains domains() { return domains; }
    public DnsManage dnsManage() { return dnsManage; }
    public Ssl ssl() { return ssl; }
    public Services services() { return services; }
    public Cart cart() { return cart; }
    public Dns dns() { return dns; }
    public Notifications notifications() { return notifications; }
    public Virtualizor virtualizor() { return virtualizor; }
    public CloudGpu cloudGpu() { return cloudGpu; }
    public CloudService cloudService() { return cloudService; }
    public NetworkServices networkServices() { return networkServices; }
    public ServiceStatus serviceStatus() { return serviceStatus; }
    public BareMetal bareMetal() { return bareMetal; }
    public Collocation collocation() { return collocation; }
    public Vcloudstack vcloudstack() { return vcloudstack; }
    public Hosting hosting() { return hosting; }
    public LocationV2 locationV2() { return locationV2; }
    public CloudInstance cloudInstance() { return cloudInstance; }
    public CloudVm cloudVm() { return cloudVm; }
    public AffiliatesAdvanced affiliatesAdvanced() { return affiliatesAdvanced; }
    public AiFactory aiFactory() { return aiFactory; }
    public PasskeyV2 passkeyV2() { return passkeyV2; }
    public EmailMfaV2 emailMfaV2() { return emailMfaV2; }
    public Vneidekyc vneidekyc() { return vneidekyc; }
    public WillExpired willExpired() { return willExpired; }
    public UrlShortener urlShortener() { return urlShortener; }
    public ProxmoxBackup proxmoxBackup() { return proxmoxBackup; }
    public CephS3 cephS3() { return cephS3; }
    public Pmg pmg() { return pmg; }
    public Proxmox proxmox() { return proxmox; }
    public Ipam ipam() { return ipam; }
    public Partner partner() { return partner; }
}
