import type { Transport } from "../session";
import type { PathParam } from "../types";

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
