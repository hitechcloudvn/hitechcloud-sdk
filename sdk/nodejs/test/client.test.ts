import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, it } from "node:test";
import {
  AuthenticationError,
  HiTechCloud,
  NotFoundError,
  RateLimitError,
  ServerError,
  TwoFactorRequiredError,
  parseRetryAfter,
  resolveBaseUrl,
} from "../src";
import { HttpClient } from "../src/http";
import { mockFetch } from "./helpers";

const ENV_KEYS = [
  "HITECHCLOUD_API_URL",
  "HITECHCLOUD_TOKEN",
  "HITECHCLOUD_REFRESH_TOKEN",
  "HITECHCLOUD_USERNAME",
  "HITECHCLOUD_PASSWORD",
];
let saved: Record<string, string | undefined> = {};

beforeEach(() => {
  saved = {};
  for (const key of ENV_KEYS) {
    saved[key] = process.env[key];
    Reflect.deleteProperty(process.env, key);
  }
});

afterEach(() => {
  for (const key of ENV_KEYS) {
    if (saved[key] === undefined) Reflect.deleteProperty(process.env, key);
    else process.env[key] = saved[key];
  }
});

const noSleep = { maxRetryDelay: 30_000 };


function makeClient(fetch: import("../src/http").FetchLike, extra: Record<string, unknown> = {}): HiTechCloud {
  const c = new HiTechCloud({ baseUrl: "legacy", token: "hbuat_test", fetch, ...noSleep, ...extra });
  return c;
}

describe("base URL", () => {
  it("defaults to production", () => {
    assert.equal(resolveBaseUrl(), "https://api.hitechcloud.vn/api");
  });

  it("resolves presets and custom URLs", () => {
    assert.equal(resolveBaseUrl("ote"), "https://ote.hitechcloud.vn/api");
    assert.equal(resolveBaseUrl("legacy"), "https://api.hitechcloud.vn/api");
    assert.equal(resolveBaseUrl("MY"), "https://api.hitechcloud.vn/api");
    assert.equal(resolveBaseUrl("https://example.test/api/"), "https://example.test/api");
    assert.equal(resolveBaseUrl(`https://example.test/api${"/".repeat(10_000)}`), "https://example.test/api");
    assert.throws(() => resolveBaseUrl("nope"));
  });

  it("reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN", async () => {
    process.env.HITECHCLOUD_API_URL = "ote";
    process.env.HITECHCLOUD_TOKEN = "hbuat_env";
    const { fetch, calls } = mockFetch([{ body: { client: { id: 1 } } }]);
    const c = new HiTechCloud({ fetch });
    await c.users.getDetails();
    assert.equal(calls[0]?.url, "https://ote.hitechcloud.vn/api/details");
    assert.equal(calls[0]?.headers.Authorization, "Bearer hbuat_env");
  });

  it("joins paths without an /api prefix for every preset", async () => {
    for (const [preset, expected] of [
      ["production", "https://api.hitechcloud.vn/api/tickets/42"],
      ["ote", "https://ote.hitechcloud.vn/api/tickets/42"],
      ["legacy", "https://api.hitechcloud.vn/api/tickets/42"],
    ] as const) {
      const { fetch, calls } = mockFetch([{ body: {} }]);
      await new HiTechCloud({ baseUrl: preset, token: "t", fetch }).support.getTicket(42);
      assert.equal(calls[0]?.url, expected);
    }
  });

  it("sends query params and JSON bodies", async () => {
    const { fetch, calls } = mockFetch([{ body: { tickets: [], page: 2 } }, { body: { success: true } }]);
    const c = makeClient(fetch);
    await c.support.listTickets({ page: 2, status: undefined });
    await c.services.setLabel(7, { label: "web" });
    assert.equal(calls[0]?.url, "https://api.hitechcloud.vn/api/tickets?page=2");
    assert.equal(calls[1]?.method, "POST");
    assert.deepEqual(calls[1]?.body, { label: "web" });
    assert.match(calls[0]?.headers["User-Agent"] ?? "", /^hitechcloud-sdk-node\/\d+\.\d+\.\d+/);
  });
});

describe("retry", () => {
  it("retries GET on 503 honouring Retry-After", async () => {
    const sleeps: number[] = [];
    const { fetch, calls } = mockFetch([
      { status: 503, headers: { "retry-after": "2" }, body: { error: "busy" } },
      { status: 502, body: {} },
      { body: { services: [] } },
    ]);
    const http = new HttpClient({
      baseUrl: "https://x.test",
      timeoutMs: 1000,
      userAgent: "t",
      retry: { maxRetries: 3, baseDelayMs: 100, maxDelayMs: 30_000 },
      fetch,
      sleep: async (ms) => {
        sleeps.push(ms);
      },
      random: () => 0.5,
    });
    const result = await http.request("GET", "/service");
    assert.deepEqual(result, { services: [] });
    assert.equal(calls.length, 3);
    assert.equal(sleeps[0], 2000);
    assert.equal(sleeps[1], 150);
  });

  it("does not retry POST on 503", async () => {
    const { fetch, calls } = mockFetch([{ status: 503, body: { error: "down" } }]);
    await assert.rejects(makeClient(fetch).request("POST", "/tickets", { body: {} }), ServerError);
    assert.equal(calls.length, 1);
  });

  it("gives up with RateLimitError when Retry-After exceeds the cap", async () => {
    const { fetch, calls } = mockFetch([{ status: 429, headers: { "retry-after": "3600" }, body: { error: ["to_many_requests"] } }]);
    const error = await makeClient(fetch).users.getDetails().catch((e: unknown) => e);
    assert.ok(error instanceof RateLimitError);
    assert.equal(error.retryAfter, 3600);
    assert.equal(error.status, 429);
    assert.equal(error.message, "to_many_requests");
    assert.equal(calls.length, 1);
  });

  it("stops after maxRetries", async () => {
    const { fetch, calls } = mockFetch([
      { status: 504 },
      { status: 504 },
      { status: 504 },
    ]);
    const http = new HttpClient({
      baseUrl: "https://x.test",
      timeoutMs: 1000,
      userAgent: "t",
      retry: { maxRetries: 2, baseDelayMs: 1, maxDelayMs: 10 },
      fetch,
      sleep: async () => undefined,
    });
    await assert.rejects(http.request("GET", "/x"), ServerError);
    assert.equal(calls.length, 3);
  });

  it("parses Retry-After dates", () => {
    const now = Date.parse("2026-01-01T00:00:00Z");
    assert.equal(parseRetryAfter("Thu, 01 Jan 2026 00:00:10 GMT", now), 10);
    assert.equal(parseRetryAfter("5"), 5);
    assert.equal(parseRetryAfter("soon"), undefined);
  });
});

describe("authentication", () => {
  it("logs in lazily with username/password and refreshes once on 401", async () => {
    const { fetch, calls } = mockFetch([
      { body: { token: "jwt1", refresh: "r1" } },
      { status: 401, body: { error: ["invalid_token"] } },
      { body: { token: "jwt2", refresh: "r2" } },
      { body: { client: { id: 1 } } },
    ]);
    const c = new HiTechCloud({ baseUrl: "legacy", username: "u@example.com", password: "p", fetch });
    const details = await c.users.getDetails();
    assert.deepEqual(details, { client: { id: 1 } });
    assert.deepEqual(calls[0]?.body, { username: "u@example.com", password: "p" });
    assert.equal(calls[0]?.headers.Authorization, undefined);
    assert.equal(calls[1]?.headers.Authorization, "Bearer jwt1");
    assert.equal(calls[2]?.url, "https://api.hitechcloud.vn/api/token?refresh_token=r1");
    assert.equal(calls[3]?.headers.Authorization, "Bearer jwt2");
    assert.equal(c.refreshToken, "r2");
  });

  it("does not loop when the refreshed token is also rejected", async () => {
    const { fetch, calls } = mockFetch([
      { status: 401, body: { error: "unauthorized" } },
      { body: { token: "jwt2", refresh: "r2" } },
      { status: 401, body: { error: "unauthorized" } },
    ]);
    const c = new HiTechCloud({ baseUrl: "legacy", token: "jwt1", refreshToken: "r1", fetch });
    await assert.rejects(c.users.getDetails(), AuthenticationError);
    assert.equal(calls.length, 3);
  });

  it("does not try to refresh a personal access token", async () => {
    const { fetch, calls } = mockFetch([{ status: 401, body: { error: "invalid_token" } }]);
    await assert.rejects(makeClient(fetch).users.getDetails(), AuthenticationError);
    assert.equal(calls.length, 1);
  });

  it("raises TwoFactorRequiredError when no code is available", async () => {
    const { fetch } = mockFetch([{ status: 401, body: { error: ["2fa_required"] } }]);
    const c = new HiTechCloud({ baseUrl: "legacy", fetch });
    await assert.rejects(c.login("u@example.com", "p"), TwoFactorRequiredError);
  });

  it("completes a two-factor login with a callback", async () => {
    const { fetch, calls } = mockFetch([
      { body: { mfa_required: true, mfa_token: "abc" } },
      { body: { token: "jwt", refresh: "r" } },
    ]);
    const c = new HiTechCloud({ baseUrl: "legacy", fetch });
    const pair = await c.login("u@example.com", "p", { onTwoFactor: () => "123456" });
    assert.equal(pair.token, "jwt");
    assert.deepEqual(calls[1]?.body, {
      username: "u@example.com",
      password: "p",
      code: "123456",
      mfa: "123456",
      mfa_token: "abc",
    });
    assert.equal(c.token, "jwt");
  });

  it("logout clears tokens", async () => {
    const { fetch } = mockFetch([{ body: { status: true } }]);
    const c = new HiTechCloud({ baseUrl: "legacy", token: "jwt", refreshToken: "r", fetch });
    await c.logout();
    assert.equal(c.token, undefined);
    assert.equal(c.refreshToken, undefined);
  });
});

describe("errors and pagination", () => {
  it("maps 404 to NotFoundError with status and body", async () => {
    const { fetch } = mockFetch([{ status: 404, body: { error: ["not_found"] } }]);
    const error = await makeClient(fetch).services.get(1).catch((e: unknown) => e);
    assert.ok(error instanceof NotFoundError);
    assert.equal(error.status, 404);
    assert.deepEqual(error.body, { error: ["not_found"] });
  });

  it("paginates until an empty or repeated page", async () => {
    const { fetch, calls } = mockFetch([
      { body: { tickets: [{ id: 1 }, { id: 2 }], page: { current: 0, total: 3 } } },
      { body: { tickets: [{ id: 3 }], page: { current: 1, total: 3 } } },
      { body: { tickets: [], page: { current: 2, total: 3 } } },
    ]);
    const items = [];
    for await (const item of makeClient(fetch).paginate("/tickets", { itemsKey: "tickets" })) items.push(item);
    assert.deepEqual(items, [{ id: 1 }, { id: 2 }, { id: 3 }]);
    assert.equal(calls.length, 3);
    assert.equal(calls[0]?.url, "https://api.hitechcloud.vn/api/tickets?page=0");

    const lastPage = mockFetch([{ body: { tickets: [{ id: 1 }], page: { current: 0, total: 1 } } }]);
    const one = [];
    for await (const item of makeClient(lastPage.fetch).paginate("/tickets", { itemsKey: "tickets", perPage: 50 })) one.push(item);
    assert.equal(one.length, 1);
    assert.equal(lastPage.calls[0]?.url, "https://api.hitechcloud.vn/api/tickets?page=0&perpage=50");

    const repeated = mockFetch([{ body: { tickets: [{ id: 1 }] } }, { body: { tickets: [{ id: 1 }] } }]);
    const seen = [];
    for await (const item of makeClient(repeated.fetch).paginate("/tickets", { itemsKey: "tickets" })) seen.push(item);
    assert.equal(seen.length, 1);
  });

  it("keeps every resource group of v1", () => {
    const c = makeClient(mockFetch([]).fetch);
    for (const name of ["auth", "users", "services", "domains", "dnsManage", "dns", "ssl", "billing", "support", "partner"]) {
      assert.ok(name in c, name);
    }
  });
});

