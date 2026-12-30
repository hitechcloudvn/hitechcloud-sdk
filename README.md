<p align="center"><img src="docs/presentation/images/banner-en.png" alt="HiTechCloud User API SDK: Services, domains, DNS, billing and tickets of your HiTechCloud account in eleven languages"></p>

# HiTechCloud User API SDK

**English** · [Tiếng Việt](README.vi.md)

Client libraries for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api), the same account API that the customer portal offers: 353 operations on 297 paths in 51 groups. Customers and partners use them for scripts, internal tools and integrations. You need a personal access token from my.hitechcloud.vn, or the public demo account of the OTE sandbox.

**Showcase**: [features, flow, components](docs/presentation/SHOWCASE.md) · **Overview deck**: [PowerPoint](docs/presentation/hitechcloud-sdk-en.pptx), [PDF](docs/presentation/hitechcloud-sdk-en.pdf)

<p align="center"><img src="docs/presentation/images/features-en.png" alt="What the v2 SDKs share: Three ways to sign in; Bounded retries; Typed errors; Pagination; OTE sandbox; Checked paths"></p>

## How it works

<p align="center"><img src="docs/presentation/images/flow-en.png" alt="Create a token → Set the environment → Call a group → Handle errors"></p>

## Base URL and environments

[![CI](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Documentation: <https://developers.hitechcloud.vn/sdk>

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

1. **Personal access token (recommended for scripts, CI and CLI).** Create one at my.hitechcloud.vn, **API & MCP**, then export `HITECHCLOUD_TOKEN=hbuat_...`. Sent as `Authorization: Bearer hbuat_...`; never refreshed.
2. **Email and password.** `POST /login` returns `{token, refresh}`; the SDK logs in lazily, refreshes once with `POST /token` when a request gets `401`, and retries that request once.
3. **Two-factor authentication.** If the server response to `/login` asks for a second factor, the SDK calls your handler (or uses the code you passed) and sends the login again with the code in `code`/`mfa`. Without a code it raises a typed *TwoFactorRequired* error carrying the server challenge.

Public OTE demo account (sandbox only): `demo@ote.hitechcloud.vn` / `ote-demo-2026`.

## Retries, errors and pagination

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

> **Install from GitHub.** The npm and PyPI packages are not published yet: install Node.js from the tarball attached to each [GitHub release](https://github.com/hitechcloudvn/hitechcloud-sdk/releases) and Python from the git tag, as shown below. PHP (Packagist), Rust (crates.io) and Go (module proxy) come from their registries; Java, Kotlin, C# and Ruby packages are on GitHub Packages (needs a GitHub token) or build from source; Swift and Dart resolve straight from the git tag.

### TypeScript / JavaScript

```bash
npm install https://github.com/hitechcloudvn/hitechcloud-sdk/releases/download/v2.3.0/hitechcloud-sdk-2.3.0.tgz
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
pip install "hitechcloud-sdk @ git+https://github.com/hitechcloudvn/hitechcloud-sdk@v2.3.0#subdirectory=sdk/python"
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
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2@v2.3.0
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
hitechcloud-sdk = "2.3"   # features = ["blocking"] for a synchronous client
```

```rust
let client = hitechcloud_sdk::HiTechCloud::new()?; // reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
let details = client.users.get_details().await?;
```

### Kotlin (JVM, Android)

```kotlin
implementation("vn.hitechcloud:hitechcloud-sdk-kotlin:2.3.0") // GitHub Packages; see sdk/kotlin
```

```kotlin
val api = HiTechCloud(HiTechCloudOptions()) // reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
val details = api.users.getDetails()
```

### Swift (iOS, macOS, Linux)

`Package.swift` is at the repository root, so SwiftPM resolves the package from a tag:

```swift
.package(url: "https://github.com/hitechcloudvn/hitechcloud-sdk.git", from: "2.3.0")
// .product(name: "HiTechCloudSDK", package: "hitechcloud-sdk")
```

```swift
let api = try HiTechCloud(HiTechCloudOptions(token: "hbuat_..."))
let details = try await api.users.getDetails()
```

### Dart / Flutter

```yaml
hitechcloud_sdk:
  git: { url: https://github.com/hitechcloudvn/hitechcloud-sdk.git, path: sdk/dart, ref: v2.3.0 }
```

```dart
final api = HiTechCloud(token: 'hbuat_...');
final details = await api.users.getDetails();
```

Java, C# and Ruby follow the same model; see each folder under [`sdk/`](sdk).

### Endpoints that are not in the User API

Every call an SDK makes is checked in CI against [`openapi.json`](openapi.json), a copy of the production spec <https://api.hitechcloud.vn/openapi.json> (`tools/check_spec_paths.py`). Since 2.3.0 the methods whose endpoint does not exist (Proxmox Backup `service/{id}/pbs*`, VM storage/images/rDNS/hostname/rebuild-network, `EmailMfaV2`, `PasskeyV2`, `Vneidekyc`) keep their names but raise an *EndpointNotAvailable* error without sending a request; see [CHANGELOG.md](CHANGELOG.md).

## Languages

| Language | Package | Status |
|----------|---------|--------|
| Python | `hitechcloud-sdk` (git tag; PyPI later) | v2 (retry, refresh, 2FA) |
| TypeScript / Node.js | `hitechcloud-sdk` (release tarball; npm later) | v2 (retry, refresh, 2FA) |
| PHP | `hitechcloud/sdk` (Composer) | v2 (retry, refresh, 2FA) |
| Go | `github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2` | v2 (retry, refresh, 2FA) |
| Ruby | `hitechcloud` (GitHub Packages / git) | v2 (retry, refresh, 2FA) |
| Java | `vn.hitechcloud:hitechcloud-sdk` (GitHub Packages) | v2 (retry, refresh, 2FA) |
| C# | `HiTechCloud.SDK` (build from source) | v2 (retry, refresh, 2FA) |
| Kotlin | `vn.hitechcloud:hitechcloud-sdk-kotlin` (GitHub Packages) | v2 (retry, refresh, 2FA) |
| Swift | `HiTechCloudSDK` (SwiftPM, root `Package.swift`) | v2 (retry, refresh, 2FA) |
| Rust | `hitechcloud-sdk` (crates.io) | v2 (retry, refresh, 2FA) |
| Dart/Flutter | `hitechcloud_sdk` (git; pub.dev later) | v2 (retry, refresh, 2FA) |
| R | `hitechcloudsdk` (`sdk/r`) | v1, build from source |
| Julia | `HiTechCloudSDK.jl` | v1, build from source |
| Clojure | `hitechcloud/sdk` (`sdk/clojure`) | v1, build from source |
| OCaml | `hitechcloud-sdk` (`sdk/ocaml`) | v1, build from source |
| Objective-C | HiTechCloudSDK (`sdk/objc`) | v1, build from source |
| Shell (Bash) | `hitechcloud.sh` | v1, build from source |
| PowerShell | `HiTechCloud.SDK` | v1, build from source |
| C (libcurl) | `libhitechcloud` | v1, build from source |

The other languages (R, Julia, Clojure, OCaml, Objective-C, Shell, PowerShell, C, F#) are **v1, community-maintained and not tested in CI**: no retry/refresh/2FA, and their paths carry `/api`, so use the base URL without it (`https://api.hitechcloud.vn`, OTE `https://ote.hitechcloud.vn`, available as a preset since 2.3.0). Path parameters are passed by name, e.g. `id=123` fills `{id}`; before 2.3.0 the placeholders were sent literally and those calls failed. Prefer a v2 SDK for production use.

## API Groups

Generated from `openapi.json` (353 operations):

| Group | Operations |
|-------|-----------:|
| HiTechCloud AI Factory | 36 |
| Domains | 26 |
| Bare Metal & Colocation | 21 |
| Cloud Virtual Machine | 20 |
| AffiliatesAdvanced | 14 |
| Partner | 13 |
| Support | 13 |
| Ceph S3 | 11 |
| Cloud Service | 11 |
| Billing & Contracts | 10 |
| DNS Manage | 10 |
| HiTechCloudProxmox | 10 |
| WillExpired | 10 |
| DNS | 9 |
| Services | 9 |
| WebNIC SSL | 9 |
| Account Authentication | 6 |
| Affiliate | 6 |
| Cart | 6 |
| Cloud GPU | 6 |
| SSL Certificates | 6 |
| URL Shortener | 6 |
| ClouDNS | 5 |
| Contacts | 5 |
| Hosting Services | 5 |
| Virtualizor Services | 5 |
| Clientarea | 4 |
| HiTechCloudIPAM | 4 |
| HiTechCloudPMG | 4 |
| LocationV2 | 4 |
| vCloudStack Public Cloud | 4 |
| Collocation Services | 3 |
| DaouSign SSL | 3 |
| DaouSign SSL v2 | 3 |
| FibaCloud | 3 |
| HiTechCloudVirtualizor | 3 |
| Network Services | 3 |
| Notifications | 3 |
| User Profile | 3 |
| UserApiTokens | 3 |
| WebNIC SSL v3 | 3 |
| OpenClaw Management | 2 |
| OpenProvider Licenses | 2 |
| Service Status | 2 |
| Shadeform | 2 |
| Software Licensing | 2 |
| EasyDCIM | 1 |
| EasyDCIMColocation | 1 |
| IPProvisioningSingle | 1 |
| InventoryManagerProvisioning | 1 |
| Single Sign-On | 1 |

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
python3 tools/check_spec_paths.py   # every SDK call must exist in openapi.json
```

Live read-only tests run only when `HITECHCLOUD_TOKEN` (or `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`) is set; CI skips them.

## Contributing, changelog, license

See [CONTRIBUTING.md](CONTRIBUTING.md), [CHANGELOG.md](CHANGELOG.md) and [LICENSE](LICENSE) (MIT).

## Support

Open a support ticket at my.hitechcloud.vn, or an issue at <https://github.com/hitechcloudvn/hitechcloud-sdk/issues>. Service status: <https://hitechcloud.vn/trang-thai-dich-vu/>.

## Project documents

[License](LICENSE) · [Security policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Support](SUPPORT.md) · [Changelog](CHANGELOG.md)
