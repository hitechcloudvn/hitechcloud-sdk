import { AuthenticationError, HiTechCloudError, TwoFactorRequiredError } from "./errors";
import { HttpClient, type RawResponse, type RequestOptions } from "./http";
import type { HttpMethod, JsonObject, JsonValue } from "./types";

/** Supplies a second-factor code when the server asks for one. */
export type TwoFactorHandler = (challenge: JsonObject) => string | Promise<string>;

export interface LoginOptions {
  /** One-time code to send if the server requests a second factor. */
  code?: string;
  /** Called to obtain a code if the server requests a second factor. */
  onTwoFactor?: TwoFactorHandler;
}

/** Result of a successful login or refresh. */
export interface TokenPair extends JsonObject {
  token: string;
  refresh: string | null;
}

/** Anything resources can send requests through. */
export interface Transport {
  request<T = JsonObject>(method: HttpMethod, path: string, opts?: RequestOptions): Promise<T>;
}

const TWO_FACTOR_KEY = /^(mfa|2fa|tfa|twofa|two_?factor|otp|totp)(_?(required|enabled|needed|pending))?$/i;
const TWO_FACTOR_FLAG = /^(requires?|need|needs)_?(mfa|2fa|tfa|two_?factor|otp|totp)$/i;
const TWO_FACTOR_TEXT = /(2fa|mfa|tfa|two[ _-]?factor|\botp\b|totp|authenticator|verification code)/i;
/** Fields echoed back on the second login step when the server returns them. */
const CHALLENGE_FIELDS = ["mfa_token", "tfa_token", "challenge", "challenge_id", "login_token", "session", "session_id"];

function asObject(value: JsonValue | undefined): JsonObject {
  return value && typeof value === "object" && !Array.isArray(value) ? value : {};
}

function stringField(body: JsonObject, key: string): string | undefined {
  const value = body[key];
  return typeof value === "string" && value !== "" ? value : undefined;
}

/**
 * Heuristic: does this login response ask for a second factor?
 * The User API signals this in its response; the SDK looks for typical flags or messages.
 */
export function isTwoFactorChallenge(raw: RawResponse): boolean {
  const body = asObject(raw.body);
  if (stringField(body, "token")) return false;
  for (const [key, value] of Object.entries(body)) {
    if ((TWO_FACTOR_KEY.test(key) || TWO_FACTOR_FLAG.test(key)) && value !== false && value !== null && value !== 0) {
      return true;
    }
  }
  const messages = [body.error, body.message, body.errors].flatMap((m) => (Array.isArray(m) ? m : [m]));
  return messages.some((m) => typeof m === "string" && TWO_FACTOR_TEXT.test(m));
}

export interface SessionOptions {
  http: HttpClient;
  token?: string;
  refreshToken?: string;
  username?: string;
  password?: string;
  login?: LoginOptions;
}

/** Holds credentials and tokens; logs in lazily and refreshes once on 401. */
export class Session implements Transport {
  private readonly http: HttpClient;
  private refresh: string | undefined;
  private username: string | undefined;
  private password: string | undefined;
  private readonly loginOptions: LoginOptions;
  private pendingLogin: Promise<TokenPair> | undefined;
  private pendingRecover: Promise<boolean> | undefined;

  constructor(options: SessionOptions) {
    this.http = options.http;
    this.http.setToken(options.token);
    this.refresh = options.refreshToken;
    this.username = options.username;
    this.password = options.password;
    this.loginOptions = options.login ?? {};
  }

  get token(): string | undefined {
    return this.http.token;
  }

  get refreshToken(): string | undefined {
    return this.refresh;
  }

  setTokens(token: string | undefined, refreshToken?: string): void {
    this.http.setToken(token);
    this.refresh = refreshToken;
  }

  /** True when the current token is a personal access token (`hbuat_...`). */
  get usesPersonalToken(): boolean {
    return this.http.token?.startsWith("hbuat_") ?? false;
  }

  /** `POST /login`, handling a second-factor step when the server asks for one. */
  async login(username: string, password: string, options: LoginOptions = {}): Promise<TokenPair> {
    this.username = username;
    this.password = password;
    const opts = { ...this.loginOptions, ...options };
    const first = await this.http.requestRaw("POST", "/login", { body: { username, password }, token: null });
    let raw = first;
    if (isTwoFactorChallenge(first)) {
      const challenge = asObject(first.body);
      const code = opts.code ?? (opts.onTwoFactor ? await opts.onTwoFactor(challenge) : undefined);
      if (code === undefined || code === "") {
        throw new TwoFactorRequiredError(
          "Two-factor authentication required: pass `code` or `onTwoFactor`",
          first.status,
          first.body,
          first.headers,
        );
      }
      const body: JsonObject = { username, password, code, mfa: code };
      for (const field of CHALLENGE_FIELDS) {
        const value = challenge[field];
        if (value !== undefined) body[field] = value;
      }
      raw = await this.http.requestRaw("POST", "/login", { body, token: null });
    }
    return this.store(HttpClient.unwrap<JsonObject>(raw));
  }

  private store(result: JsonObject): TokenPair {
    const token = stringField(result, "token");
    if (!token) {
      throw new AuthenticationError("Response did not contain a token", 200, result);
    }
    const refresh = stringField(result, "refresh") ?? stringField(result, "refresh_token") ?? null;
    this.http.setToken(token);
    this.refresh = refresh ?? undefined;
    return { ...result, token, refresh };
  }

  /** Exchange the refresh token for a new token pair (`POST /token`). */
  async refreshSession(): Promise<TokenPair> {
    const refresh = this.refresh;
    if (!refresh) {
      throw new AuthenticationError("No refresh token available", 401);
    }
    const result = await this.http.request<JsonObject>("POST", "/token", {
      query: { refresh_token: refresh },
      body: { refresh_token: refresh },
      token: null,
    });
    return this.store(result);
  }

  /** `POST /logout`; local tokens are cleared even if the call fails. */
  async logout(): Promise<JsonObject> {
    try {
      return await this.http.request<JsonObject>("POST", "/logout");
    } finally {
      this.setTokens(undefined);
    }
  }

  private async ensureToken(): Promise<void> {
    if (this.http.token || !this.username || !this.password) return;
    this.pendingLogin ??= this.login(this.username, this.password).finally(() => {
      this.pendingLogin = undefined;
    });
    await this.pendingLogin;
  }

  /** Try to obtain a fresh token after a 401. Returns false when nothing could be done. */
  private recover(): Promise<boolean> {
    if (this.usesPersonalToken) return Promise.resolve(false);
    this.pendingRecover ??= (async (): Promise<boolean> => {
      try {
        if (this.refresh) {
          await this.refreshSession();
          return true;
        }
        if (this.username && this.password) {
          await this.login(this.username, this.password);
          return true;
        }
        return false;
      } catch (error) {
        if (error instanceof HiTechCloudError && !(error instanceof TwoFactorRequiredError)) return false;
        throw error;
      } finally {
        this.pendingRecover = undefined;
      }
    })();
    return this.pendingRecover;
  }

  /** Authenticated request: logs in lazily, refreshes once on 401 and retries the call once. */
  async request<T = JsonObject>(method: HttpMethod, path: string, opts: RequestOptions = {}): Promise<T> {
    if (opts.token === undefined) await this.ensureToken();
    const raw = await this.http.requestRaw(method, path, opts);
    if (raw.status === 401 && opts.token === undefined && (await this.recover())) {
      return HttpClient.unwrap<T>(await this.http.requestRaw(method, path, opts));
    }
    return HttpClient.unwrap<T>(raw);
  }
}
