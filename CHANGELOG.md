> **English** | [Tiếng Việt](CHANGELOG.vi.md)

# Changelog

All notable changes to the HiTechCloud SDK will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.3.0] - 2026-12-29

### Fixed
- Every SDK call now matches the production User API spec. `openapi.json` is replaced by a copy of <https://api.hitechcloud.vn/openapi.json> (Swagger 2.0, 297 paths / 353 operations; the old file was a hand-written OpenAPI 3.0 subset with 88 paths), and the new CI step `tools/check_spec_paths.py` fails when any SDK (all 20 languages) or `mcp/server.js` calls a path or method that is not in it.
- Remapped to the spec in every language: domain sync is `POST /domain/{id}/sync`; e-mail forwarding is `/domain/{id}/emforwarding`; domain availability is `POST /domain/lookup` with `{"name": ...}`; DNSSEC add is `PUT /domain/{id}/dnssec` and delete is `DELETE /domain/{id}/dnssec/{key}` (no key = argument error, no request); bare-metal IP edit is `POST /service/{id}/ips/{ip}`; power actions are `POST /service/{id}/poweron|poweroff|reboot` (aliases on/start, off/stop/shutdown, restart/reset; anything else = argument error); bandwidth graphs are `GET /service/{id}/bandwidth`; interface IPs are `GET /service/{id}/vms/{vm}/ips?iface=...`; Java/C#/Ruby AI Factory template update is `POST /service/{id}/templates/{tid}/update`.
- v1 SDKs (C, Clojure, F#, Julia, Objective-C, OCaml, PowerShell, R, Shell): path placeholders such as `{id}` are now filled from the named parameters (they were sent literally); a missing value is a client-side error. OTE base URL preset added. Several of them did not compile/load (C, F#, Clojure `deps.edn`, Julia, OCaml module name, Objective-C header, PowerShell module scope) and were repaired, but they are still community-maintained and not tested in CI.
- `mcp/server.js`: start/stop use `poweron`/`poweroff`, DNS zones use `GET /dns` (1.0.1).
- Versions are aligned at 2.3.0 in every package (Go, Python, Node.js, Rust, Java, C#, Ruby and PHP were still 2.1.0 at tag v2.2.0).

### Deprecated
- Methods whose endpoint does not exist in the User API keep their names and signatures but raise a new *EndpointNotAvailable* error (`EndpointNotAvailableError` / `EndpointNotAvailableException`, Go `ErrEndpointNotAvailable`, Rust `Error::EndpointNotAvailable`, Swift `.endpointNotAvailable`) without sending a request: all of `ProxmoxBackup` (`service/{id}/pbs*`), `EmailMfaV2`, `PasskeyV2` and `Vneidekyc`; CloudInstance disk usage, storage list/resize, images list/create, VM IP add/delete, VM rDNS get/set (use NetworkServices rDNS on `service/{id}/rdns`) and rebuild network; CloudService VM `setHostname` (use BareMetal `setHostname` on `service/{id}/hostname`). They returned 404 before.

### Changed
- Install instructions: npm and PyPI packages are not published, so Node.js installs from the `hitechcloud-sdk-<version>.tgz` attached to the GitHub Release (new `assets` job in `release.yml`, also attaches the Python sdist/wheel) and Python from the git tag; Java/Kotlin from GitHub Packages, C# from source, Ruby from git. README "API Groups" is generated from the spec.
- Java: `deleteDnssec(id, key)` added; `deleteDnssec(id)` is deprecated. C#: `DeleteDnssecAsync` takes an optional `key`, `PowerAsync` data is optional. Python `delete_dnssec_record` takes an optional `key`. Ruby `delete_dnssec(id, key = nil)`. Swift: new `HiTechCloudError.Kind.endpointNotAvailable` case (exhaustive `switch` statements need it).

## [2.2.0] - 2026-12-27

### Added
- Kotlin SDK v2 (`sdk/kotlin`, `vn.hitechcloud:hitechcloud-sdk-kotlin`): JVM 8+ and Android, coroutines (`suspend`), kotlinx.serialization `JsonObject` results, OkHttp transport (pluggable `HttpEngine`), `Flow` pagination. Published to GitHub Packages with `GITHUB_TOKEN` and to Maven Central when the `MAVEN_CENTRAL_*` / `MAVEN_GPG_*` secrets exist.
- Swift SDK v2 (`sdk/swift`, product `HiTechCloudSDK`): async/await on `URLSession` (pluggable `HTTPTransport`), no dependencies, iOS 15+, macOS 12+, tvOS 15+, watchOS 8+ and Linux; `Session` is an actor; `AsyncThrowingStream` pagination. `Package.swift` moved to the repository root so SwiftPM resolves the package from a git tag (`.package(url: "https://github.com/hitechcloudvn/hitechcloud-sdk.git", from: "2.2.0")`).
- Dart SDK v2 (`sdk/dart`, `hitechcloud_sdk`): pure Dart on `package:http`, null safe, works with Flutter (web included); `Stream` pagination. pub.dev automated publishing runs when the `PUB_DEV_ENABLED` variable is `true`.
- All three are on par with the other v2 SDKs: base URL presets and the `HITECHCLOUD_*` environment variables, personal access tokens (`hbuat_...`, never refreshed) or JWT with lazy email/password login, a two-factor code or handler (typed two-factor-required error carrying the challenge), one refresh through `POST /token` on `401` then one retry, bounded retries (`429` for every method, `502`/`503`/`504` and network errors only for GET/HEAD, `Retry-After` honoured up to 30 s), typed errors with status, code, message and body. All 345 methods use the same names as the other v2 SDKs (generated from `sdk/nodejs/scripts/endpoints.json`).
- Unit tests with a mocked HTTP layer (MockWebServer, a mock `HTTPTransport`, `MockClient`), one call per endpoint; CI jobs `kotlin` (Gradle, JDK 17 and 21), `swift-macos`, `swift-linux` and `dart` (`dart analyze`, `dart test`).

### Changed
- Kotlin, Swift and Dart replace the earlier unfinished stubs (artifact `vn.hitechcloud:hitechcloud-sdk-kotlin`, Swift module `HiTechCloudSDK`, Dart package `hitechcloud_sdk`, all versioned 2.2.0). The other language packages are unchanged and stay at 2.1.0.

## [2.1.0] - 2026-12-27

### Added
- PHP: root `composer.json`, so `hitechcloud/sdk` is installable from Packagist (`composer require hitechcloud/sdk`). Every language package is versioned 2.1.0.
- Rust SDK v2 (`sdk/rust`), on par with the other v2 SDKs: async client on `reqwest` + `tokio`, optional `blocking` feature (`hitechcloud_sdk::blocking::HiTechCloud`), `serde` bodies and `thiserror` errors. Base URL presets (`production`, `ote`, `legacy`/`my`) and the shared `HITECHCLOUD_*` environment variables; personal access tokens (`hbuat_...`) or JWT with lazy email/password login, one refresh through `POST /token` on `401` then one retry; two-factor handler or code, typed `Error::TwoFactorRequired` carrying the server challenge; bounded retries (`429` for every method, `502`/`503`/`504` and network errors only for idempotent methods, `Retry-After` honoured up to 30 s, exponential backoff with jitter); typed errors with status, code, message and body; `Paginator`; generic `request`. All 345 methods use the same names as the other v2 SDKs.
- Rust unit tests with a mocked HTTP server (wiremock) and an optional live read-only test; CI job `rust` (`cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`); release job `crates` that publishes to crates.io only when the `CARGO_REGISTRY_TOKEN` secret exists.

### Changed
- Rust (breaking): the crate is renamed `hitechcloud_sdk` → `hitechcloud-sdk` (the library is still imported as `hitechcloud_sdk`) and versioned 2.1.0. `Client::new(base_url, token, timeout, retries)` is replaced by `HiTechCloud::new()` / `HiTechCloud::builder()`; resource methods take typed path parameters and bodies, and endpoint paths no longer carry `/api` (the default base URL is now `https://api.hitechcloud.vn/api` instead of `https://api.hitechcloud.vn`).

### Security
- Rust: credentials (token, password, refresh token) are never sent over plain `http://` except to loopback hosts (`localhost`, `127.0.0.0/8`, `::1`); the client returns `Error::Config` instead. Test credentials are generated at run time.

### Fixed
- Rust: path parameters were sent literally (`/service/{id}`), request bodies and query parameters were ignored, and error statuses were not reported as errors.
- PHP: resource methods that take a domain, certificate, invoice, contact, notification, status, link, state or expiring-item ID now put that ID into the path (they used an undefined `$serviceId` and sent requests such as `PUT /domain//ns`). Also matched the spec for `Domains::sync` (POST), `Domains::checkAvailability` (`POST /domain/lookup`), e-mail forwarding (`/emforwarding`), DNSSEC add (PUT) and delete (`/dnssec/{key}`), and `BareMetal::powerAction` (`POST /service/{id}/reboot|poweroff|poweron`). Regression test `ResourcePathsTest`.
- Base URL presets now include the `/api` prefix that the public gateway serves: `production` = `https://api.hitechcloud.vn/api`, `ote` = `https://ote.hitechcloud.vn/api` (TypeScript/JavaScript, Python, Go, PHP, Java, C#, Ruby). Endpoint paths are unchanged (`GET /details`).
- `legacy` / `my` are now compatibility aliases of `production`: `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`.
- README: removed the temporary "use `HITECHCLOUD_API_URL=https://my.hitechcloud.vn/api`" note; `api.hitechcloud.vn` and `ote.hitechcloud.vn` are live.

## [2.0.0] - 2026-12-27

### Breaking changes
- Endpoint paths no longer carry the `/api` prefix in the TypeScript/JavaScript, Python, Go, PHP, Java, C# and Ruby SDKs. The base URL decides it: presets `production` (`https://api.hitechcloud.vn`, default), `ote` (`https://ote.hitechcloud.vn`) and `legacy`/`my` (`https://my.hitechcloud.vn/api`). If you passed a custom base URL such as `https://my.hitechcloud.vn`, pass `https://my.hitechcloud.vn/api` (or `legacy`) now.
- Node.js SDK rewritten in strict TypeScript; it now ships `dist/` with type declarations, uses the built-in `fetch` (Node.js 18+) and drops the `axios` dependency. Requests are no longer sent from the constructor: password login happens lazily on the first call.
- Error classes carry `status` and `body` (old `statusCode`/`data` kept as aliases where they existed); 400 now maps to the validation error, and rate-limit errors report `retryAfter` only when the server sent it.
- Python now requires 3.10+ (3.9 reached end of life in October 2025), PHP 8.1+, Ruby 3.0+; Node.js package requires 18+.
- `auth.login` sends `username` (not `email`), as the API expects; `auth.refreshToken` sends the refresh token.

### Added
- Base URL presets and environment variables shared by all v2 SDKs: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`, `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`, `HITECHCLOUD_PASSWORD`.
- Personal access tokens (`hbuat_...`) as the recommended authentication; JWT login with automatic refresh on `401` (once, then the request is retried once); generic two-factor step driven by the server response (code sent in `code`/`mfa`), with a typed *TwoFactorRequired* error; logout clears stored tokens.
- Bounded retries: `429` for every method, `502`/`503`/`504` and network errors only for GET/HEAD; `Retry-After` honoured, otherwise exponential backoff with jitter; waits above a cap (30 s) are not taken.
- `User-Agent: hitechcloud-sdk-<lang>/<version>`, per-request timeout, typed network/timeout errors.
- Pagination helpers (TS, Python, Go, PHP) for `?page=N&perpage=M` lists (pages count from 0, stop at `page.total`).
- Generic `request`/`Do` call for any endpoint; unit tests with mocked HTTP for base URLs, retries, refresh and 2FA in all seven SDKs; optional live read-only tests gated on the environment variables.
- CI: lint/type checks (eslint + tsc, ruff + mypy, go vet), publish jobs for npm, PyPI, Packagist, NuGet, RubyGems and Maven Central that run only when the matching secret exists.
- Notes pointing `skills/` and `agents/` to `hitechcloudvn/hitechcloud-skills`, and `mcp/` to the official MCP server `https://mcp.hitechcloud.vn/mcp`.

### Fixed
- Node.js resources ignored path parameters (`{id}` was sent literally), query parameters and some request bodies; all 345 methods are regenerated.
- Java (`String.format("%id")`) and C# (`string.Format("{id}")`) path formatting threw at runtime for every method with a path parameter.
- Ruby resources passed bodies positionally to keyword-only HTTP helpers (`ArgumentError`).
- PHP `auth` methods sent no body; Go login sent `email` instead of `username`.
- README examples used an outdated OTE demo password; they now use environment variables or the public demo account `demo@ote.hitechcloud.vn` / `ote-demo-2026`. Documentation links point to developers.hitechcloud.vn.

## [1.3.0] - 2026-11-16

### Added
- Bilingual Vietnamese/English standardization across the entire repository (README, docs, guides, SDK docs, examples, agents, skills)
- GitLab CI/CD pipeline (`.gitlab-ci.yml`) with tests and tag-based releases
- `workflow_dispatch` on the Release workflow to publish releases for existing tags
- Missing C# SDK README (`sdk/csharp/README.md` + `README.vi.md`)
- Bilingual code comments in examples

### Fixed
- Pinned `maven-resources-plugin` to `3.3.1` in `sdk/java/pom.xml` (the default lifecycle version `3.5.0` is not published on Maven Central) — unblocks the Java CI job
- Corrected development paths in README (`cd sdk/python`, `cd sdk/nodejs`)
- Fixed YAML block-scalar indentation in `.gitlab-ci.yml` that prevented GitLab pipelines from creating jobs

## [1.2.0] - 2026-11-15

### Changed
- Moved repositories to the `hitechcloudvn` organization on GitHub and GitLab
- Normalized Go module path to `github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2`
- Pointed Julia, Objective-C, and Swift SDK references to the monorepo
- Standardized commit authorship to Nguyễn Thanh An (thanhan92f1)

## [1.1.0] - 2026-11-15

### Changed
- Synchronized latest User API sources
- Added build artifact tracking for release pipeline

## [1.0.0] - 2024-12-01

### Added
- Initial release with 7 language SDKs (Python, Node.js, PHP, Go, Ruby, Java, C#)
- 39 resource modules covering all User API endpoints
- OpenAPI 3.0 specification
- Comprehensive documentation
- CI/CD pipelines for all languages
- Examples for all supported languages
- Agent configurations and MCP server

[1.3.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/releases/tag/v1.0.0
