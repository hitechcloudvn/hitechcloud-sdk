import type { JsonValue } from "./types";

function messageFrom(body: JsonValue | undefined, status: number): string {
  if (body && typeof body === "object" && !Array.isArray(body)) {
    const candidate = body.error ?? body.message ?? body.errors;
    if (typeof candidate === "string" && candidate !== "") {
      return candidate;
    }
    if (Array.isArray(candidate) && candidate.length > 0) {
      return candidate.map((item) => (typeof item === "string" ? item : JSON.stringify(item))).join("; ");
    }
  }
  return status > 0 ? `HTTP ${status}` : "Request failed";
}

/** Base class for every error raised by the SDK. */
export class HiTechCloudError extends Error {
  /** HTTP status code, or 0 when no response was received. */
  readonly status: number;
  /** Parsed response body (JSON when possible, otherwise text). */
  readonly body: JsonValue | undefined;
  /** Response headers (lower-case names). */
  readonly headers: Readonly<Record<string, string>>;

  constructor(
    message: string | undefined,
    status = 0,
    body?: JsonValue,
    headers: Readonly<Record<string, string>> = {},
  ) {
    super(message ?? messageFrom(body, status));
    this.name = new.target.name;
    this.status = status;
    this.body = body;
    this.headers = headers;
  }

  /** @deprecated Use `status`. */
  get statusCode(): number {
    return this.status;
  }

  /** @deprecated Use `body`. */
  get data(): JsonValue | undefined {
    return this.body;
  }
}

export class AuthenticationError extends HiTechCloudError {}
export class AuthorizationError extends HiTechCloudError {}
export class NotFoundError extends HiTechCloudError {}
export class ValidationError extends HiTechCloudError {}
export class ServerError extends HiTechCloudError {}

export class RateLimitError extends HiTechCloudError {
  /** Seconds to wait before retrying, when the server said so. */
  readonly retryAfter: number | undefined;

  constructor(
    message: string | undefined,
    status: number,
    body: JsonValue | undefined,
    headers: Readonly<Record<string, string>>,
    retryAfter: number | undefined,
  ) {
    super(message, status, body, headers);
    this.retryAfter = retryAfter;
  }
}

/** The connection failed or was interrupted before a response arrived. */
export class NetworkError extends HiTechCloudError {}

/** The request exceeded the configured timeout. */
export class TimeoutError extends NetworkError {}

/**
 * The server asked for a second authentication factor and no code was supplied.
 * `body` holds the server response (the challenge).
 */
export class TwoFactorRequiredError extends AuthenticationError {}

/** Build the most specific error for an HTTP error response. */
export function errorForResponse(
  status: number,
  body: JsonValue | undefined,
  headers: Readonly<Record<string, string>>,
  retryAfter: number | undefined,
): HiTechCloudError {
  const message = messageFrom(body, status);
  if (status === 401) return new AuthenticationError(message, status, body, headers);
  if (status === 403) return new AuthorizationError(message, status, body, headers);
  if (status === 404) return new NotFoundError(message, status, body, headers);
  if (status === 400 || status === 422) return new ValidationError(message, status, body, headers);
  if (status === 429) return new RateLimitError(message, status, body, headers, retryAfter);
  if (status >= 500) return new ServerError(message, status, body, headers);
  return new HiTechCloudError(message, status, body, headers);
}

/**
 * The SDK method's endpoint is not part of the HiTechCloud User API (openapi.json); no request was sent.
 * `operation` is the SDK method, `endpoint` the old request (e.g. `GET service/{id}/pbs`).
 */
export class EndpointNotAvailableError extends HiTechCloudError {
  readonly operation: string;
  readonly endpoint: string;

  constructor(operation: string, endpoint: string, hint = "") {
    super(`${operation} is not available in the HiTechCloud User API (${endpoint})${hint ? `; ${hint}` : ""}`);
    this.operation = operation;
    this.endpoint = endpoint;
  }
}
