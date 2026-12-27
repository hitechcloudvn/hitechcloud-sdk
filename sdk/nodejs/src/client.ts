import {
  ENV_PASSWORD,
  ENV_REFRESH_TOKEN,
  ENV_USERNAME,
  fromEnv,
  resolveBaseUrl,
  resolveToken,
} from "./config";
import { HttpClient, type FetchLike, type RequestOptions } from "./http";
import { paginate, type PaginateOptions } from "./paginate";
import * as R from "./resources";
import { Session, type LoginOptions, type TokenPair, type TwoFactorHandler } from "./session";
import type { HttpMethod, JsonObject, JsonValue } from "./types";
import { USER_AGENT } from "./version";

export interface HiTechCloudOptions {
  /**
   * Base URL or preset name: `production` (https://api.hitechcloud.vn/api, default), `ote`
   * (https://ote.hitechcloud.vn/api) or `legacy` (https://api.hitechcloud.vn/api).
   * Falls back to the `HITECHCLOUD_API_URL` environment variable.
   */
  baseUrl?: string;
  /** Personal access token (`hbuat_...`, recommended) or JWT. Falls back to `HITECHCLOUD_TOKEN`. */
  token?: string;
  /** Refresh token from `POST /login`. Falls back to `HITECHCLOUD_REFRESH_TOKEN`. */
  refreshToken?: string;
  /** Account email for password login (lazy, on first request). Falls back to `HITECHCLOUD_USERNAME`. */
  username?: string;
  /** Account password. Falls back to `HITECHCLOUD_PASSWORD`. */
  password?: string;
  /** Second-factor code for password login, if the server asks for one. */
  twoFactorCode?: string;
  /** Called to obtain a second-factor code when the server asks for one. */
  onTwoFactor?: TwoFactorHandler;
  /** Request timeout in milliseconds. Default 30000. */
  timeout?: number;
  /** Retries for 429 (any method) and 502/503/504 or network errors (GET/HEAD only). Default 3. */
  maxRetries?: number;
  /** Longest single wait between retries in milliseconds. Default 30000. */
  maxRetryDelay?: number;
  /** Custom User-Agent suffix, appended after `hitechcloud-sdk-node/<version>`. */
  userAgent?: string;
  /** Custom fetch implementation (testing, proxies). Defaults to global fetch. */
  fetch?: FetchLike;
  /** Extra headers sent with every request. */
  headers?: Record<string, string>;
}

/** Client for the HiTechCloud User API. */
export class HiTechCloud {
  readonly baseUrl: string;
  /** @internal */
  readonly session: Session;
  readonly auth: R.AuthResource;
  readonly users: R.UsersResource;
  readonly services: R.ServicesResource;
  readonly domains: R.DomainsResource;
  readonly dnsManage: R.DnsManageResource;
  readonly dns: R.DnsResource;
  readonly ssl: R.SSLResource;
  readonly billing: R.BillingResource;
  readonly support: R.SupportResource;
  readonly contacts: R.ContactsResource;
  readonly cart: R.CartResource;
  readonly notifications: R.NotificationsResource;
  readonly affiliate: R.AffiliateResource;
  readonly cloudGpu: R.CloudGpuResource;
  readonly virtualizor: R.VirtualizorResource;
  readonly cloudService: R.CloudServiceResource;
  readonly networkServices: R.NetworkServicesResource;
  readonly serviceStatus: R.ServiceStatusResource;
  readonly bareMetal: R.BareMetalResource;
  readonly collocation: R.CollocationResource;
  readonly vcloudstack: R.VCloudStackResource;
  readonly hosting: R.HostingResource;
  readonly locationV2: R.LocationV2Resource;
  readonly cloudInstance: R.CloudInstanceResource;
  readonly cloudVm: R.CloudVmResource;
  readonly affiliatesAdvanced: R.AffiliatesAdvancedResource;
  readonly aiFactory: R.AiFactoryResource;
  readonly passkeyV2: R.PasskeyV2Resource;
  readonly emailMfaV2: R.EmailMfaV2Resource;
  readonly vneidekyc: R.VNeIdeKycResource;
  readonly willExpired: R.WillExpiredResource;
  readonly urlShortener: R.UrlShortenerResource;
  readonly proxmoxBackup: R.ProxmoxBackupResource;
  readonly cephS3: R.CephS3Resource;
  readonly pmg: R.PmgResource;
  readonly proxmox: R.ProxmoxResource;
  readonly ipam: R.IpamResource;
  readonly partner: R.PartnerResource;

  constructor(options: HiTechCloudOptions = {}) {
    this.baseUrl = resolveBaseUrl(options.baseUrl);
    const http = new HttpClient({
      baseUrl: this.baseUrl,
      timeoutMs: options.timeout ?? 30_000,
      userAgent: options.userAgent ? `${USER_AGENT} ${options.userAgent}` : USER_AGENT,
      retry: {
        maxRetries: options.maxRetries ?? 3,
        baseDelayMs: 500,
        maxDelayMs: options.maxRetryDelay ?? 30_000,
      },
      fetch: options.fetch,
      headers: options.headers,
    });
    const token = resolveToken(options.token);
    const useEnvCredentials = token === undefined && options.username === undefined;
    const login: LoginOptions = { code: options.twoFactorCode, onTwoFactor: options.onTwoFactor };
    this.session = new Session({
      http,
      token,
      refreshToken: fromEnv(options.refreshToken, ENV_REFRESH_TOKEN),
      username: useEnvCredentials ? fromEnv(undefined, ENV_USERNAME) : options.username,
      password: useEnvCredentials ? process.env[ENV_PASSWORD] : options.password,
      login,
    });
    this.auth = new R.AuthResource(this.session);
    this.users = new R.UsersResource(this.session);
    this.services = new R.ServicesResource(this.session);
    this.domains = new R.DomainsResource(this.session);
    this.dnsManage = new R.DnsManageResource(this.session);
    this.dns = new R.DnsResource(this.session);
    this.ssl = new R.SSLResource(this.session);
    this.billing = new R.BillingResource(this.session);
    this.support = new R.SupportResource(this.session);
    this.contacts = new R.ContactsResource(this.session);
    this.cart = new R.CartResource(this.session);
    this.notifications = new R.NotificationsResource(this.session);
    this.affiliate = new R.AffiliateResource(this.session);
    this.cloudGpu = new R.CloudGpuResource(this.session);
    this.virtualizor = new R.VirtualizorResource(this.session);
    this.cloudService = new R.CloudServiceResource(this.session);
    this.networkServices = new R.NetworkServicesResource(this.session);
    this.serviceStatus = new R.ServiceStatusResource(this.session);
    this.bareMetal = new R.BareMetalResource(this.session);
    this.collocation = new R.CollocationResource(this.session);
    this.vcloudstack = new R.VCloudStackResource(this.session);
    this.hosting = new R.HostingResource(this.session);
    this.locationV2 = new R.LocationV2Resource(this.session);
    this.cloudInstance = new R.CloudInstanceResource(this.session);
    this.cloudVm = new R.CloudVmResource(this.session);
    this.affiliatesAdvanced = new R.AffiliatesAdvancedResource(this.session);
    this.aiFactory = new R.AiFactoryResource(this.session);
    this.passkeyV2 = new R.PasskeyV2Resource(this.session);
    this.emailMfaV2 = new R.EmailMfaV2Resource(this.session);
    this.vneidekyc = new R.VNeIdeKycResource(this.session);
    this.willExpired = new R.WillExpiredResource(this.session);
    this.urlShortener = new R.UrlShortenerResource(this.session);
    this.proxmoxBackup = new R.ProxmoxBackupResource(this.session);
    this.cephS3 = new R.CephS3Resource(this.session);
    this.pmg = new R.PmgResource(this.session);
    this.proxmox = new R.ProxmoxResource(this.session);
    this.ipam = new R.IpamResource(this.session);
    this.partner = new R.PartnerResource(this.session);
  }

  /** Current bearer token, if any. */
  get token(): string | undefined {
    return this.session.token;
  }

  /** Current refresh token, if any. */
  get refreshToken(): string | undefined {
    return this.session.refreshToken;
  }

  /** Replace the stored tokens (for example a token saved from an earlier login). */
  setToken(token: string | undefined, refreshToken?: string): void {
    this.session.setTokens(token, refreshToken);
  }

  /** Log in with email and password (`POST /login`) and store the token pair. */
  login(username: string, password: string, options: LoginOptions = {}): Promise<TokenPair> {
    return this.session.login(username, password, options);
  }

  /** Refresh the token pair now (`POST /token`). Normally done automatically on 401. */
  refresh(): Promise<TokenPair> {
    return this.session.refreshSession();
  }

  /** Log out (`POST /logout`) and clear stored tokens. */
  logout(): Promise<JsonObject> {
    return this.session.logout();
  }

  /** Call any endpoint (path without the `/api` prefix), e.g. `request("GET", "/details")`. */
  request<T = JsonObject>(method: HttpMethod, path: string, options: RequestOptions = {}): Promise<T> {
    return this.session.request<T>(method, path, options);
  }

  /** Iterate items of a paged list (pages from 0), e.g. `paginate("/tickets", { itemsKey: "tickets", perPage: 50 })`. */
  paginate(path: string, options: PaginateOptions): AsyncGenerator<JsonValue, void, undefined> {
    return paginate(this.session, path, options);
  }
}
