import { errorForResponse, NetworkError, TimeoutError } from "./errors";
import type { HttpMethod, JsonObject, JsonValue, QueryParams } from "./types";

/** Status codes that are retried (429 for every method, the rest only for idempotent ones). */
export const RETRYABLE_STATUS: ReadonlySet<number> = new Set([429, 502, 503, 504]);
const IDEMPOTENT: ReadonlySet<HttpMethod> = new Set<HttpMethod>(["GET", "HEAD", "OPTIONS"]);

export type FetchLike = (input: string, init: RequestInit) => Promise<Response>;

export interface RetryOptions {
  /** Maximum number of retries after the first attempt. Default 3. */
  maxRetries: number;
  /** Base delay for exponential backoff in milliseconds. Default 500. */
  baseDelayMs: number;
  /** Upper bound for a single wait in milliseconds; longer Retry-After values are not waited for. Default 30000. */
  maxDelayMs: number;
}

export interface HttpClientOptions {
  baseUrl: string;
  timeoutMs: number;
  userAgent: string;
  retry: RetryOptions;
  fetch?: FetchLike;
  /** Injected for tests. */
  sleep?: (ms: number) => Promise<void>;
  /** Injected for tests; returns a number in [0, 1). */
  random?: () => number;
  headers?: Record<string, string>;
}

export interface RequestOptions {
  query?: QueryParams;
  body?: JsonValue;
  headers?: Record<string, string>;
  /** Override the bearer token for this request (`null` sends none). */
  token?: string | null;
}

export interface RawResponse {
  status: number;
  headers: Record<string, string>;
  body: JsonValue | undefined;
}

const defaultSleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/** Parse a Retry-After header (delta seconds or HTTP date) into seconds. */
export function parseRetryAfter(value: string | undefined, now: number = Date.now()): number | undefined {
  if (value === undefined || value.trim() === "") return undefined;
  const trimmed = value.trim();
  if (/^\d+(\.\d+)?$/.test(trimmed)) return Number(trimmed);
  const date = Date.parse(trimmed);
  if (Number.isNaN(date)) return undefined;
  return Math.max(0, (date - now) / 1000);
}

function headersToRecord(headers: Headers): Record<string, string> {
  const out: Record<string, string> = {};
  headers.forEach((value, key) => {
    out[key.toLowerCase()] = value;
  });
  return out;
}

function buildQuery(query: QueryParams | undefined): string {
  if (!query) return "";
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(query)) {
    if (value !== undefined && value !== null) params.append(key, String(value));
  }
  const text = params.toString();
  return text === "" ? "" : `?${text}`;
}

async function parseBody(response: Response): Promise<JsonValue | undefined> {
  const text = await response.text();
  if (text === "") return undefined;
  try {
    return JSON.parse(text) as JsonValue;
  } catch {
    return text;
  }
}

/** Low-level HTTP transport with timeout, bounded retries and typed errors. */
export class HttpClient {
  readonly baseUrl: string;
  private readonly options: HttpClientOptions;
  private readonly fetchImpl: FetchLike;
  private readonly sleep: (ms: number) => Promise<void>;
  private readonly random: () => number;
  private bearer: string | undefined;

  constructor(options: HttpClientOptions) {
    this.options = options;
    this.baseUrl = options.baseUrl;
    const globalFetch: FetchLike | undefined =
      typeof fetch === "function" ? (input, init) => fetch(input, init) : undefined;
    const impl = options.fetch ?? globalFetch;
    if (!impl) {
      throw new Error("No fetch implementation available: use Node.js 18+ or pass options.fetch");
    }
    this.fetchImpl = impl;
    this.sleep = options.sleep ?? defaultSleep;
    this.random = options.random ?? Math.random;
  }

  get token(): string | undefined {
    return this.bearer;
  }

  setToken(token: string | undefined): void {
    this.bearer = token;
  }

  clearToken(): void {
    this.bearer = undefined;
  }

  /** Delay before retry `attempt` (0-based): exponential with equal jitter, capped. */
  backoffMs(attempt: number): number {
    const { baseDelayMs, maxDelayMs } = this.options.retry;
    const exp = Math.min(maxDelayMs, baseDelayMs * 2 ** attempt);
    return exp / 2 + this.random() * (exp / 2);
  }

  /** Send a request and return the raw response without throwing on HTTP errors. */
  async requestRaw(method: HttpMethod, path: string, opts: RequestOptions = {}): Promise<RawResponse> {
    const url = `${this.baseUrl}${path.startsWith("/") ? path : `/${path}`}${buildQuery(opts.query)}`;
    const headers: Record<string, string> = {
      Accept: "application/json",
      "User-Agent": this.options.userAgent,
      ...this.options.headers,
      ...opts.headers,
    };
    const token = opts.token === undefined ? this.bearer : opts.token;
    if (token) headers.Authorization = `Bearer ${token}`;
    let payload: string | undefined;
    if (opts.body !== undefined) {
      headers["Content-Type"] = "application/json";
      payload = JSON.stringify(opts.body);
    }

    const { maxRetries, maxDelayMs } = this.options.retry;
    const idempotent = IDEMPOTENT.has(method);
    for (let attempt = 0; ; attempt++) {
      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), this.options.timeoutMs);
      let response: Response;
      try {
        response = await this.fetchImpl(url, { method, headers, body: payload, signal: controller.signal });
      } catch (error) {
        clearTimeout(timer);
        const timedOut = controller.signal.aborted;
        if (idempotent && attempt < maxRetries) {
          await this.sleep(this.backoffMs(attempt));
          continue;
        }
        const reason = error instanceof Error ? error.message : String(error);
        if (timedOut) {
          throw new TimeoutError(`Request timed out after ${this.options.timeoutMs} ms: ${method} ${path}`);
        }
        throw new NetworkError(`Network error: ${method} ${path}: ${reason}`);
      }
      let body: JsonValue | undefined;
      try {
        body = await parseBody(response);
      } finally {
        clearTimeout(timer);
      }
      const responseHeaders = headersToRecord(response.headers);
      const status = response.status;
      if (RETRYABLE_STATUS.has(status) && attempt < maxRetries && (status === 429 || idempotent)) {
        const retryAfter = parseRetryAfter(responseHeaders["retry-after"]);
        const delay = retryAfter !== undefined ? retryAfter * 1000 : this.backoffMs(attempt);
        if (delay <= maxDelayMs) {
          await this.sleep(delay);
          continue;
        }
      }
      return { status, headers: responseHeaders, body };
    }
  }

  /** Send a request; throws a typed {@link HiTechCloudError} for HTTP status >= 400. */
  async request<T = JsonObject>(method: HttpMethod, path: string, opts: RequestOptions = {}): Promise<T> {
    const raw = await this.requestRaw(method, path, opts);
    return HttpClient.unwrap<T>(raw);
  }

  /** Convert a raw response into a result or throw the matching error. */
  static unwrap<T = JsonObject>(raw: RawResponse): T {
    if (raw.status >= 400) {
      const reset = parseRetryAfter(raw.headers["x-ratelimit-reset"]);
      const retryAfter =
        parseRetryAfter(raw.headers["retry-after"]) ?? (reset !== undefined && reset <= 86_400 ? reset : undefined);
      throw errorForResponse(raw.status, raw.body, raw.headers, retryAfter);
    }
    if (raw.body === undefined) return {} as T;
    if (typeof raw.body === "object" && raw.body !== null && !Array.isArray(raw.body)) return raw.body as T;
    return { data: raw.body } as T;
  }
}
