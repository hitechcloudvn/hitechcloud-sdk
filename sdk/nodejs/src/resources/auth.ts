import type { JsonObject } from "../types";
import { BaseResource } from "./base";

/**
 * Account Authentication endpoints, called directly.
 * Prefer `client.login()` / `client.logout()`, which also store or clear the tokens.
 */
export class AuthResource extends BaseResource {
  /** POST /login - Obtain a token pair (does not store it; see `client.login`). */
  login(username: string, password: string, extra: JsonObject = {}): Promise<JsonObject> {
    return this.t.request("POST", "/login", { body: { ...extra, username, password }, token: null });
  }

  /** POST /logout - Invalidate the current token. */
  logout(): Promise<JsonObject> {
    return this.t.request("POST", "/logout");
  }

  /** POST /token - Exchange a refresh token for a new token pair. */
  refreshToken(refreshToken: string): Promise<JsonObject> {
    return this.t.request("POST", "/token", {
      query: { refresh_token: refreshToken },
      body: { refresh_token: refreshToken },
      token: null,
    });
  }

  /** POST /revoke - Invalidate the token and refresh token. */
  revokeToken(): Promise<JsonObject> {
    return this.t.request("POST", "/revoke");
  }

  /** POST /passwordreset - Send a password reset email. */
  passwordReset(email: string): Promise<JsonObject> {
    return this.t.request("POST", "/passwordreset", { body: { email }, token: null });
  }

  /** POST /signup - Create an account. `extra` may hold company, phone, address, ... */
  signup(email: string, password: string, firstName: string, lastName: string, extra: JsonObject = {}): Promise<JsonObject> {
    return this.t.request("POST", "/signup", {
      body: { ...extra, email, password, first_name: firstName, last_name: lastName },
      token: null,
    });
  }
}
