> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud User API SDK

[![CI](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Official multi-language SDK for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api): services, domains, DNS, billing, support tickets, SSL certificates and more (348 endpoints in 38 groups).

Documentation: <https://developers.hitechcloud.vn/sdk>

## Base URL and environments

| Preset | Base URL | Use |
|--------|----------|-----|
| `production` (default) | `https://api.hitechcloud.vn/api` | Your real account |
| `ote` | `https://ote.hitechcloud.vn/api` | Sandbox with sample data (public demo account below) |
| `legacy` (alias `my`) | `https://api.hitechcloud.vn/api` | Kept for compatibility; same as `production` |

The `/api` prefix is part of the base URL, so endpoint paths never repeat it: `GET /details` becomes `https://api.hitechcloud.vn/api/details`.

> `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`; HTTP clients often drop `Authorization` on redirects, so use the presets above.

Every v2 SDK reads the same environment variables:

| Variable | Meaning |
|----------|---------|
| `HITECHCLOUD_API_URL` | Base URL or preset name |
| `HITECHCLOUD_TOKEN` | Personal access token `hbuat_...` (recommended) or a JWT |
| `HITECHCLOUD_REFRESH_TOKEN` | Refresh token from `POST /login` (optional) |
| `HITECHCLOUD_USERNAME` / `HITECHCLOUD_PASSWORD` | Email/password login when no token is set |

## Authentication

1. **Personal access token (recommended for scripts, CI and CLI).** Create one at my.hitechcloud.vn → **API & MCP**, then export `HITECHCLOUD_TOKEN=hbuat_...`. Sent as `Authorization: Bearer hbuat_...`; never refreshed.
2. **Email and password.** `POST /login` returns `{token, refresh}`; the SDK logs in lazily, refreshes once with `POST /token` when a request gets `401`, and retries that request once.
3. **Two-factor authentication.** If the server response to `/login` asks for a second factor, the SDK calls your handler (or uses the code you passed) and sends the login again with the code in `code`/`mfa`. Without a code it raises a typed *TwoFactorRequired* error carrying the server challenge.

Public OTE demo account (sandbox only): `demo@ote.hitechcloud.vn` / `ote-demo-2026`.

## Reliability built in

1. Bounded retries: `429` for every method, `502`/`503`/`504` and network errors only for `GET`/`HEAD`; waits follow `Retry-After`, otherwise exponential backoff with jitter; waits longer than 30 s are not taken (you get a rate-limit error with `retryAfter`).
2. Per-request timeout (30 s default) and `User-Agent: hitechcloud-sdk-<lang>/<version>`.
3. Typed errors carrying HTTP status and body (authentication, authorization, not found, validation, rate limit, server, network, two-factor).
4. Pagination helper for list endpoints with `?page=N&perpage=M` (pages count from 0; e.g. `GET /tickets` returns `{tickets, page: {current, total}}`).

## Quick start

```bash
export HITECHCLOUD_API_URL=https://api.hitechcloud.vn/api   # OTE: https://ote.hitechcloud.vn/api
export HITECHCLOUD_TOKEN=hbuat_xxx                          # my.hitechcloud.vn → API & MCP
curl -s "$HITECHCLOUD_API_URL/details" -H "Authorization: Bearer $HITECHCLOUD_TOKEN"
```

### TypeScript / JavaScript

```bash
npm install hitechcloud-sdk
```

```ts
import { HiTechCloud } from "hitechcloud-sdk";

const client = new HiTechCloud(); // reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
const { services } = await client.services.list();
for await (const ticket of client.paginate("/tickets", { itemsKey: "tickets", perPage: 50 })) {
  console.log(ticket);
}

// Sandbox with the public demo account
const ote = new HiTechCloud({ baseUrl: "ote", username: "demo@ote.hitechcloud.vn", password: "ote-demo-2026" });
```

### Python

```bash
pip install hitechcloud-sdk
```

```python
from hitechcloud import HiTechCloud

client = HiTechCloud()  # reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
print(client.billing.get_balance())
for ticket in client.paginate("/tickets", "tickets", per_page=50):
    print(ticket["subject"])
```

### Go

```bash
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2
```

```go
client, err := hitechcloud.NewClient() // reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
if err != nil { log.Fatal(err) }
details, err := client.Users.GetDetails()
```

### PHP

```bash
composer require hitechcloud/sdk
```

```php
$client = new HiTechCloud\SDK\HiTechCloud(); // reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
$services = $client->services->list();
```

### Rust

```toml
hitechcloud-sdk = "2.1"   # features = ["blocking"] for a synchronous client
```

```rust
let client = hitechcloud_sdk::HiTechCloud::new()?; // reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
let details = client.users.get_details().await?;
```

### Kotlin (JVM, Android)

```kotlin
implementation("vn.hitechcloud:hitechcloud-sdk-kotlin:2.2.0") // GitHub Packages; see sdk/kotlin
```

```kotlin
val api = HiTechCloud(HiTechCloudOptions()) // reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
val details = api.users.getDetails()
```

### Swift (iOS, macOS, Linux)

`Package.swift` is at the repository root, so SwiftPM resolves the package from a tag:

```swift
.package(url: "https://github.com/hitechcloudvn/hitechcloud-sdk.git", from: "2.2.0")
// .product(name: "HiTechCloudSDK", package: "hitechcloud-sdk")
```

```swift
let api = try HiTechCloud(HiTechCloudOptions(token: "hbuat_..."))
let details = try await api.users.getDetails()
```

### Dart / Flutter

```yaml
hitechcloud_sdk:
  git: { url: https://github.com/hitechcloudvn/hitechcloud-sdk.git, path: sdk/dart, ref: v2.2.0 }
```

```dart
final api = HiTechCloud(token: 'hbuat_...');
final details = await api.users.getDetails();
```

Java, C# and Ruby follow the same model; see each folder under [`sdk/`](sdk).

## Supported Languages

| Language | Package | Status |
|----------|---------|--------|
| Python | `hitechcloud-sdk` (PyPI) | ✅ v2 (retry, refresh, 2FA) |
| TypeScript / Node.js | `hitechcloud-sdk` (npm) | ✅ v2 (retry, refresh, 2FA) |
| PHP | `hitechcloud/sdk` (Composer) | ✅ v2 (retry, refresh, 2FA) |
| Go | `github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2` | ✅ v2 (retry, refresh, 2FA) |
| Ruby | `hitechcloud` (RubyGems) | ✅ v2 (retry, refresh, 2FA) |
| Java | `vn.hitechcloud:hitechcloud-sdk` (Maven) | ✅ v2 (retry, refresh, 2FA) |
| C# | `HiTechCloud.SDK` (NuGet) | ✅ v2 (retry, refresh, 2FA) |
| Kotlin | `vn.hitechcloud:hitechcloud-sdk-kotlin` (Maven) | ✅ v2 (retry, refresh, 2FA) |
| Swift | `HiTechCloudSDK` (SwiftPM, root `Package.swift`) | ✅ v2 (retry, refresh, 2FA) |
| Rust | `hitechcloud-sdk` (crates.io) | ✅ v2 (retry, refresh, 2FA) |
| Dart/Flutter | `hitechcloud_sdk` (pub.dev) | ✅ v2 (retry, refresh, 2FA) |
| R | `hitechcloudsdk` (CRAN) | ✅ |
| Julia | `HiTechCloudSDK.jl` | ✅ |
| Clojure | `hitechcloud/sdk` (Clojars) | ✅ |
| OCaml | `hitechcloud-sdk` (opam) | ✅ |
| Objective-C | HiTechCloudSDK (CocoaPods) | ✅ |
| Shell (Bash) | `hitechcloud.sh` | ✅ |
| PowerShell | `HiTechCloud.SDK` | ✅ |
| C (libcurl) | `libhitechcloud` | ✅ |

The other languages are community-grade ports of the v1 surface; their endpoint paths may still carry the old `/api` prefix (use them with base URL `https://api.hitechcloud.vn`, without `/api`, or prefer one of the v2 SDKs).

## API Groups

| Group | Endpoints | Description |
|-------|-----------|-------------|
| Account Authentication | 6 | Login, logout, token refresh, signup |
| User Profile | 3 | View/update account details, logs |
| Affiliate | 6 | Summary, campaigns, commissions, payouts |
| Billing & Contracts | 6 | Balance, invoices, payment methods |
| Support | 13 | Tickets, departments, news, knowledgebase |
| Contacts | 5 | CRUD contacts, privileges |
| Domains | 25 | WHOIS, nameservers, EPP, registration |
| DNS Manage | 10 | DNS records, DNSSEC, nameserver registration |
| SSL Certificates | 6 | List, order, download certificates |
| Services | 9 | List, details, cancel, renew, billing cycle |
| Cart | 6 | Categories, products, orders, quotes |
| DNS | 8 | DNS zones and records management |
| Notifications | 3 | Portal notifications |
| Virtualizor Services | 4 | VM suspend, unsuspend, rebuild, SSH keys |
| Cloud GPU | 6 | VM reboot, start, stop, firewall rules |

## Related tools

| Tool | Where |
|------|-------|
| Docs: SDK | <https://developers.hitechcloud.vn/sdk> |
| Docs: User API reference | <https://developers.hitechcloud.vn/user-api> |
| CLI `hitechcloud` | [hitechcloudvn/hitechcloud-cli](https://github.com/hitechcloudvn/hitechcloud-cli) · <https://developers.hitechcloud.vn/cli> |
| MCP for AI assistants (Claude, ChatGPT, Cursor, VS Code...) | `https://mcp.hitechcloud.vn/mcp` · <https://developers.hitechcloud.vn/ket-noi-mcp> |
| Claude Code plugin and Agent Skills | [hitechcloudvn/hitechcloud-skills](https://github.com/hitechcloudvn/hitechcloud-skills) · <https://developers.hitechcloud.vn/claude-plugin> |
| VS Code extension | [hitechcloudvn/hitechcloud-vscode](https://github.com/hitechcloudvn/hitechcloud-vscode) · <https://developers.hitechcloud.vn/vscode> |

The folders [`skills/`](skills), [`agents/`](agents) and [`mcp/`](mcp) in this repository are kept for reference; new work lives in the repositories above.

## Development

```bash
cd sdk/nodejs && npm install && npm run lint && npm test
cd sdk/python && pip install -e ".[dev]" && ruff check . && pytest
cd sdk/go && go vet ./... && go test ./...
cd sdk/php && composer install && vendor/bin/phpunit
cd sdk/rust && cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --all-features
```

Live read-only tests run only when `HITECHCLOUD_TOKEN` (or `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`) is set; CI skips them.

## Contributing, changelog, license

See [CONTRIBUTING.md](CONTRIBUTING.md), [CHANGELOG.md](CHANGELOG.md) and [LICENSE](LICENSE) (MIT).

## Support

Open a support ticket at my.hitechcloud.vn, or an issue at <https://github.com/hitechcloudvn/hitechcloud-sdk/issues>. Service status: <https://hitechcloud.vn/trang-thai-dich-vu/>.
