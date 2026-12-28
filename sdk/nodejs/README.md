> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud SDK for TypeScript / JavaScript

Official TypeScript / JavaScript SDK for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Docs: <https://developers.hitechcloud.vn/sdk>

Written in strict TypeScript, ships type declarations, no runtime dependencies (uses the built-in `fetch`, Node.js 18+). Resource classes are generated from `scripts/endpoints.json` by `scripts/generate-resources.py`.

## Installation

```bash
npm install https://github.com/hitechcloudvn/hitechcloud-sdk/releases/download/v2.3.0/hitechcloud-sdk-2.3.0.tgz
```

## Base URL

| Preset | URL |
|--------|-----|
| `production` (default) | `https://api.hitechcloud.vn/api` |
| `ote` | `https://ote.hitechcloud.vn/api` (sandbox, demo `demo@ote.hitechcloud.vn` / `ote-demo-2026`) |
| `legacy` / `my` | `https://api.hitechcloud.vn/api` (compatibility alias of `production`) |

The `/api` prefix is part of the base URL; paths never repeat it. `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`; HTTP clients often drop `Authorization` on redirects, so use the presets above.
Environment: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`, `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`, `HITECHCLOUD_PASSWORD`.

## Quick start

Create a personal access token at my.hitechcloud.vn → **API & MCP**.

```ts
import { HiTechCloud, RateLimitError, TwoFactorRequiredError } from "hitechcloud-sdk";

// 1. Personal access token (recommended): reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
const client = new HiTechCloud();

// or explicitly
const legacy = new HiTechCloud({ baseUrl: "legacy", token: process.env.HITECHCLOUD_TOKEN });

const details = await client.users.getDetails();
const { invoices } = await client.billing.listInvoices();
const raw = await client.request("GET", "/balance"); // any endpoint, no /api prefix

for await (const ticket of client.paginate("/tickets", { itemsKey: "tickets", perPage: 50 })) {
  console.log(ticket);
}
```

## Authentication

```ts
// 2. Email + password (lazy login, refresh once on 401)
const ote = new HiTechCloud({ baseUrl: "ote", username: "demo@ote.hitechcloud.vn", password: "ote-demo-2026" });

// 3. Two-factor: supply a code or a handler
await client.login("you@example.com", "secret", { onTwoFactor: async (challenge) => promptForCode(challenge) });
```

Personal access tokens (`hbuat_...`) are never refreshed. JWTs from `/login` are refreshed once on `401` via `POST /token`, then the request is retried once.

## Errors and retries

```ts
try {
  await client.services.get(123);
} catch (e) {
  if (e instanceof RateLimitError) console.log("retry after", e.retryAfter);
  else if (e instanceof TwoFactorRequiredError) console.log("2FA needed", e.body);
  else throw e; // HiTechCloudError has .status and .body
}
```

`429` is retried for every method and `502`/`503`/`504`/network errors only for `GET`/`HEAD`, honouring `Retry-After` (else exponential backoff with jitter), at most `maxRetries` times and never waiting longer than the retry-delay cap.

Methods whose endpoint is not part of the User API (`openapi.json`): every `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2` and `VNeIdeKyc` method, and on `CloudInstance` the disk usage, storage, images, add/delete IP, VM rDNS and rebuild-network calls plus `CloudService` VM hostname, are deprecated since 2.3.0: they send no request and fail with `EndpointNotAvailableError` (a `HiTechCloudError`). See the CHANGELOG for the calls that moved to the spec path (domain sync, email forwarding, availability, DNSSEC, power actions, bandwidth, IP edit).

## Options

`baseUrl`, `token`, `refreshToken`, `username`, `password`, `twoFactorCode`, `onTwoFactor`, `timeout` (ms, 30000), `maxRetries` (3), `maxRetryDelay` (ms, 30000), `userAgent`, `headers`, `fetch`

## Development

```bash
npm install
npm run lint
npm test
npm run build
```

The live read-only test runs only when `HITECHCLOUD_TOKEN` or `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD` is set.

## License

MIT
