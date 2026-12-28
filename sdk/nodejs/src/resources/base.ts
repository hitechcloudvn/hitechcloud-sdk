import { EndpointNotAvailableError, ValidationError } from "../errors";
import type { Transport } from "../session";
import type { JsonObject, PathParam } from "../types";

/** Encode one URL path segment. */
export function seg(value: PathParam): string {
  return encodeURIComponent(String(value));
}

export abstract class BaseResource {
  protected readonly t: Transport;

  constructor(transport: Transport) {
    this.t = transport;
  }
}

/** Rejects with EndpointNotAvailableError: the method's endpoint is not in the User API. */
export function notAvailable(operation: string, endpoint: string, hint: string): Promise<JsonObject> {
  return Promise.reject(new EndpointNotAvailableError(operation, endpoint, hint));
}

/** Rejects with a ValidationError for an invalid argument (no request is sent). */
export function invalidArgument(message: string): Promise<JsonObject> {
  return Promise.reject(new ValidationError(message));
}

const POWER_ROUTES: Readonly<Record<string, string>> = {
  poweron: "poweron",
  on: "poweron",
  start: "poweron",
  poweroff: "poweroff",
  off: "poweroff",
  stop: "poweroff",
  shutdown: "poweroff",
  reboot: "reboot",
  restart: "reboot",
  reset: "reboot",
};

/** Maps a power action (and its aliases) to the User API route: poweron, poweroff or reboot. */
export function powerRoute(action: PathParam): string | undefined {
  return POWER_ROUTES[String(action).trim().toLowerCase()];
}
