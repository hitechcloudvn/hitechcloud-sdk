> **English** | [Tiếng Việt](CHANGELOG.vi.md)

# Changelog

All notable changes to the HiTechCloud SDK will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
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
- Normalized Go module path to `github.com/hitechcloudvn/hitechcloud-sdk/sdk/go`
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
