package hitechcloud

import (
	"context"
	"fmt"
	"net/http"
	"os"
	"regexp"
	"strings"
	"time"
)

const (
	// ProductionURL is the production User API (default).
	ProductionURL = "https://api.hitechcloud.vn/api"
	// OTEURL is the OTE sandbox with sample data.
	OTEURL = "https://ote.hitechcloud.vn/api"
	// LegacyURL is a compatibility alias of ProductionURL (my.hitechcloud.vn/api now redirects there).
	LegacyURL = "https://api.hitechcloud.vn/api"
	// Version of this SDK.
	Version = "2.1.0"
	// UserAgent sent with every request.
	UserAgent = "hitechcloud-sdk-go/" + Version

	EnvAPIURL       = "HITECHCLOUD_API_URL"
	EnvToken        = "HITECHCLOUD_TOKEN"
	EnvRefreshToken = "HITECHCLOUD_REFRESH_TOKEN"
	EnvUsername     = "HITECHCLOUD_USERNAME"
	EnvPassword     = "HITECHCLOUD_PASSWORD"
)

// Presets maps preset names to base URLs.
var Presets = map[string]string{
	"production": ProductionURL,
	"ote":        OTEURL,
	"legacy":     LegacyURL,
	"my":         LegacyURL,
}

var httpURL = regexp.MustCompile(`(?i)^https?://`)

// ResolveBaseURL turns a preset name or URL into a base URL. Empty input falls back to
// HITECHCLOUD_API_URL, then the production preset. Endpoint paths carry no /api prefix.
func ResolveBaseURL(value string) (string, error) {
	raw := strings.TrimSpace(value)
	if raw == "" {
		raw = strings.TrimSpace(os.Getenv(EnvAPIURL))
	}
	if raw == "" {
		raw = "production"
	}
	if u, ok := Presets[strings.ToLower(raw)]; ok {
		return u, nil
	}
	if !httpURL.MatchString(raw) {
		return "", fmt.Errorf("hitechcloud: invalid base URL %q: use a preset (production, ote, legacy) or an http(s) URL", raw)
	}
	return strings.TrimRight(raw, "/"), nil
}

// HiTechCloud is the main client for the User API.
type HiTechCloud struct {
	httpClient         *HTTPClient
	Auth               *AuthResource
	Users              *UsersResource
	Services           *ServicesResource
	Domains            *DomainsResource
	DnsManage          *DnsManageResource
	Dns                *DnsResource
	Ssl                *SslResource
	Billing            *BillingResource
	Support            *SupportResource
	Contacts           *ContactsResource
	Cart               *CartResource
	Notifications      *NotificationsResource
	Affiliate          *AffiliateResource
	CloudGpu           *CloudGpuResource
	Virtualizor        *VirtualizorResource
	CloudService       *CloudServiceResource
	NetworkServices    *NetworkServicesResource
	ServiceStatus      *ServiceStatusResource
	BareMetal          *BareMetalResource
	Collocation        *CollocationResource
	VCloudStack        *VCloudStackResource
	Hosting            *HostingResource
	LocationV2         *LocationV2Resource
	CloudInstance      *CloudInstanceResource
	CloudVm            *CloudVmResource
	AffiliatesAdvanced *AffiliatesAdvancedResource
	AiFactory          *AiFactoryResource
	PasskeyV2          *PasskeyV2Resource
	EmailMfaV2         *EmailMfaV2Resource
	VNeIdeKyc          *VNeIdeKycResource
	WillExpired        *WillExpiredResource
	UrlShortener       *UrlShortenerResource
	ProxmoxBackup      *ProxmoxBackupResource
	CephS3             *CephS3Resource
	Pmg                *PmgResource
	Proxmox            *ProxmoxResource
	Ipam               *IpamResource
	Partner            *PartnerResource
}

// ClientOption configures the client.
type ClientOption func(*clientConfig)

type clientConfig struct {
	baseURL       string
	token         string
	refreshToken  string
	username      string
	password      string
	eagerLogin    bool
	twoFactor     TwoFactorHandler
	timeout       time.Duration
	maxRetries    int
	maxRetryDelay time.Duration
	userAgent     string
	httpClient    *http.Client
}

// WithToken sets a personal access token (hbuat_..., recommended) or JWT.
func WithToken(token string) ClientOption { return func(c *clientConfig) { c.token = token } }

// WithRefreshToken sets the refresh token obtained from POST /login.
func WithRefreshToken(token string) ClientOption {
	return func(c *clientConfig) { c.refreshToken = token }
}

// WithEmail logs in with email and password when the client is created.
func WithEmail(email, password string) ClientOption {
	return func(c *clientConfig) { c.username, c.password, c.eagerLogin = email, password, true }
}

// WithTwoFactor sets the handler that supplies a second-factor code when the server asks for one.
func WithTwoFactor(handler TwoFactorHandler) ClientOption {
	return func(c *clientConfig) { c.twoFactor = handler }
}

// WithBaseURL sets the base URL or a preset name (production, ote, legacy).
func WithBaseURL(url string) ClientOption { return func(c *clientConfig) { c.baseURL = url } }

// WithSandbox uses the OTE sandbox.
func WithSandbox() ClientOption { return func(c *clientConfig) { c.baseURL = OTEURL } }

// WithTimeout sets the per-request timeout (default 30s).
func WithTimeout(timeout time.Duration) ClientOption {
	return func(c *clientConfig) { c.timeout = timeout }
}

// WithMaxRetries sets the retry limit (default 3).
func WithMaxRetries(retries int) ClientOption {
	return func(c *clientConfig) { c.maxRetries = retries }
}

// WithMaxRetryDelay caps a single wait between retries (default 30s); longer Retry-After values are not waited for.
func WithMaxRetryDelay(d time.Duration) ClientOption {
	return func(c *clientConfig) { c.maxRetryDelay = d }
}

// WithUserAgent appends a suffix to the User-Agent header.
func WithUserAgent(ua string) ClientOption { return func(c *clientConfig) { c.userAgent = ua } }

// WithHTTPClient uses a custom *http.Client (its Timeout replaces WithTimeout).
func WithHTTPClient(hc *http.Client) ClientOption { return func(c *clientConfig) { c.httpClient = hc } }

// NewClient creates a client. Without options it reads HITECHCLOUD_API_URL,
// HITECHCLOUD_TOKEN, HITECHCLOUD_REFRESH_TOKEN and, when no token is set,
// HITECHCLOUD_USERNAME / HITECHCLOUD_PASSWORD (lazy login).
func NewClient(opts ...ClientOption) (*HiTechCloud, error) {
	cfg := &clientConfig{timeout: 30 * time.Second, maxRetries: 3, maxRetryDelay: 30 * time.Second}
	for _, opt := range opts {
		opt(cfg)
	}
	base, err := ResolveBaseURL(cfg.baseURL)
	if err != nil {
		return nil, err
	}
	cfg.baseURL = base
	if cfg.token == "" {
		cfg.token = strings.TrimSpace(os.Getenv(EnvToken))
	}
	if cfg.refreshToken == "" {
		cfg.refreshToken = strings.TrimSpace(os.Getenv(EnvRefreshToken))
	}
	if cfg.token == "" && cfg.username == "" {
		cfg.username = strings.TrimSpace(os.Getenv(EnvUsername))
		cfg.password = os.Getenv(EnvPassword)
	}

	hc := &HiTechCloud{}
	hc.httpClient = newHTTPClient(cfg)
	hc.Auth = &AuthResource{client: hc.httpClient}
	hc.Users = &UsersResource{client: hc.httpClient}
	hc.Services = &ServicesResource{client: hc.httpClient}
	hc.Domains = &DomainsResource{client: hc.httpClient}
	hc.DnsManage = &DnsManageResource{client: hc.httpClient}
	hc.Dns = &DnsResource{client: hc.httpClient}
	hc.Ssl = &SslResource{client: hc.httpClient}
	hc.Billing = &BillingResource{client: hc.httpClient}
	hc.Support = &SupportResource{client: hc.httpClient}
	hc.Contacts = &ContactsResource{client: hc.httpClient}
	hc.Cart = &CartResource{client: hc.httpClient}
	hc.Notifications = &NotificationsResource{client: hc.httpClient}
	hc.Affiliate = &AffiliateResource{client: hc.httpClient}
	hc.CloudGpu = &CloudGpuResource{client: hc.httpClient}
	hc.Virtualizor = &VirtualizorResource{client: hc.httpClient}
	hc.CloudService = &CloudServiceResource{client: hc.httpClient}
	hc.NetworkServices = &NetworkServicesResource{client: hc.httpClient}
	hc.ServiceStatus = &ServiceStatusResource{client: hc.httpClient}
	hc.BareMetal = &BareMetalResource{client: hc.httpClient}
	hc.Collocation = &CollocationResource{client: hc.httpClient}
	hc.VCloudStack = &VCloudStackResource{client: hc.httpClient}
	hc.Hosting = &HostingResource{client: hc.httpClient}
	hc.LocationV2 = &LocationV2Resource{client: hc.httpClient}
	hc.CloudInstance = &CloudInstanceResource{client: hc.httpClient}
	hc.CloudVm = &CloudVmResource{client: hc.httpClient}
	hc.AffiliatesAdvanced = &AffiliatesAdvancedResource{client: hc.httpClient}
	hc.AiFactory = &AiFactoryResource{client: hc.httpClient}
	hc.PasskeyV2 = &PasskeyV2Resource{client: hc.httpClient}
	hc.EmailMfaV2 = &EmailMfaV2Resource{client: hc.httpClient}
	hc.VNeIdeKyc = &VNeIdeKycResource{client: hc.httpClient}
	hc.WillExpired = &WillExpiredResource{client: hc.httpClient}
	hc.UrlShortener = &UrlShortenerResource{client: hc.httpClient}
	hc.ProxmoxBackup = &ProxmoxBackupResource{client: hc.httpClient}
	hc.CephS3 = &CephS3Resource{client: hc.httpClient}
	hc.Pmg = &PmgResource{client: hc.httpClient}
	hc.Proxmox = &ProxmoxResource{client: hc.httpClient}
	hc.Ipam = &IpamResource{client: hc.httpClient}
	hc.Partner = &PartnerResource{client: hc.httpClient}

	if cfg.eagerLogin && cfg.token == "" {
		if _, err := hc.Login(cfg.username, cfg.password); err != nil {
			return nil, err
		}
	}
	return hc, nil
}

// BaseURL returns the resolved base URL.
func (c *HiTechCloud) BaseURL() string { return c.httpClient.baseURL }

// Token returns the current bearer token.
func (c *HiTechCloud) Token() string { return c.httpClient.currentToken() }

// RefreshToken returns the current refresh token.
func (c *HiTechCloud) RefreshToken() string {
	c.httpClient.mu.Lock()
	defer c.httpClient.mu.Unlock()
	return c.httpClient.refreshToken
}

// Login authenticates with email and password (POST /login) and stores the token pair.
func (c *HiTechCloud) Login(email, password string) (map[string]interface{}, error) {
	return c.LoginContext(context.Background(), email, password, "")
}

// LoginContext is Login with a context and an optional second-factor code.
func (c *HiTechCloud) LoginContext(ctx context.Context, email, password, code string) (map[string]interface{}, error) {
	return c.httpClient.login(ctx, email, password, code, nil)
}

// Refresh exchanges the refresh token for a new pair (POST /token). Done automatically on 401.
func (c *HiTechCloud) Refresh(ctx context.Context) (map[string]interface{}, error) {
	return c.httpClient.refresh(ctx)
}

// Logout calls POST /logout and clears stored tokens (even on error).
func (c *HiTechCloud) Logout() (map[string]interface{}, error) {
	defer c.httpClient.ClearToken()
	return c.httpClient.Post("/logout", nil)
}

// Do calls any endpoint; path has no /api prefix, e.g. Do(ctx, "GET", "/details", nil, nil).
func (c *HiTechCloud) Do(ctx context.Context, method, path string, body interface{}, params map[string]string) (map[string]interface{}, error) {
	return c.httpClient.Do(ctx, method, path, body, params)
}

// Paginate calls fn for every item of a paged list (?page=N, pages counted from 0; put "perpage" in params
// to choose the page size), e.g. Paginate(ctx, "/tickets", "tickets", nil, fn). GET /tickets returns
// {"tickets": [...], "page": {"current": 0, "total": 3}}. It stops after the last page reported by
// page.total, on an empty or repeated page, after 100 pages, or when fn returns an error.
func (c *HiTechCloud) Paginate(ctx context.Context, path, itemsKey string, params map[string]string, fn func(item interface{}) error) error {
	var previous string
	for page := 0; page < 100; page++ {
		query := map[string]string{}
		for k, v := range params {
			query[k] = v
		}
		query["page"] = fmt.Sprint(page)
		data, err := c.httpClient.Do(ctx, http.MethodGet, path, nil, query)
		if err != nil {
			return err
		}
		items, ok := data[itemsKey].([]interface{})
		if !ok || len(items) == 0 {
			return nil
		}
		fingerprint := fmt.Sprint(items)
		if fingerprint == previous {
			return nil
		}
		previous = fingerprint
		for _, item := range items {
			if err := fn(item); err != nil {
				return err
			}
		}
		if info, ok := data["page"].(map[string]interface{}); ok {
			if total, ok := info["total"].(float64); ok {
				current := float64(page)
				if cur, ok := info["current"].(float64); ok {
					current = cur
				}
				if current+1 >= total {
					return nil
				}
			}
		}
	}
	return nil
}
