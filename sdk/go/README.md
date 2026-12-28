> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud SDK for Go

Official Go SDK for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Docs: <https://developers.hitechcloud.vn/sdk>

Go 1.21+, standard library only.

## Installation

```bash
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2@v2.3.0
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

```go
import hitechcloud "github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2"

// 1. Personal access token (recommended): reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
client, err := hitechcloud.NewClient()
// or explicitly
client, err = hitechcloud.NewClient(hitechcloud.WithBaseURL("legacy"), hitechcloud.WithToken("hbuat_..."))

details, err := client.Users.GetDetails()
raw, err := client.Do(ctx, "GET", "/balance", nil, nil) // any endpoint, no /api prefix

err = client.Paginate(ctx, "/tickets", "tickets", map[string]string{"perpage": "50"}, func(item interface{}) error {
	fmt.Println(item)
	return nil
})
```

## Authentication

```go
// 2. Email + password (WithEmail logs in immediately; env credentials log in lazily)
ote, err := hitechcloud.NewClient(hitechcloud.WithSandbox(), hitechcloud.WithEmail("demo@ote.hitechcloud.vn", "ote-demo-2026"))

// 3. Two-factor
client, err = hitechcloud.NewClient(hitechcloud.WithTwoFactor(func(challenge map[string]interface{}) (string, error) {
	return readCode()
}))
```

Personal access tokens (`hbuat_...`) are never refreshed. JWTs from `/login` are refreshed once on `401` via `POST /token`, then the request is retried once.

## Errors and retries

```go
var rl *hitechcloud.RateLimitError
var tfa *hitechcloud.TwoFactorRequiredError
switch {
case errors.As(err, &rl):
	fmt.Println("retry after", rl.RetryAfter)
case errors.As(err, &tfa):
	fmt.Println("2FA needed", tfa.Data)
default:
	fmt.Println(hitechcloud.StatusCodeOf(err), err)
}
```

`429` is retried for every method and `502`/`503`/`504`/network errors only for `GET`/`HEAD`, honouring `Retry-After` (else exponential backoff with jitter), at most `maxRetries` times and never waiting longer than the retry-delay cap.

Methods whose endpoint is not part of the User API (`openapi.json`): every `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2` and `VNeIdeKyc` method, and on `CloudInstance` the disk usage, storage, images, add/delete IP, VM rDNS and rebuild-network calls plus `CloudService` VM hostname, are deprecated since 2.3.0: they send no request and fail with `*hitechcloud.EndpointNotAvailableError` (`errors.Is(err, hitechcloud.ErrEndpointNotAvailable)`). See the CHANGELOG for the calls that moved to the spec path (domain sync, email forwarding, availability, DNSSEC, power actions, bandwidth, IP edit).

## Options

`WithBaseURL`, `WithSandbox`, `WithToken`, `WithRefreshToken`, `WithEmail`, `WithTwoFactor`, `WithTimeout` (30s), `WithMaxRetries` (3), `WithMaxRetryDelay` (30s), `WithUserAgent`, `WithHTTPClient`

## Development

```bash
go vet ./...
go test ./...
```

The live read-only test runs only when `HITECHCLOUD_TOKEN` or `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD` is set.

## License

MIT
