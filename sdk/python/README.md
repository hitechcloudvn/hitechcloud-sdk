> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud SDK for Python

Official Python SDK for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Docs: <https://developers.hitechcloud.vn/sdk>

Typed (`py.typed`), Python 3.10+, depends only on `requests`.

## Installation

```bash
pip install "hitechcloud-sdk @ git+https://github.com/hitechcloudvn/hitechcloud-sdk@v2.3.0#subdirectory=sdk/python"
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

```python
from hitechcloud import HiTechCloud

# 1. Personal access token (recommended): reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
client = HiTechCloud()

# or explicitly
legacy = HiTechCloud(base_url="legacy", token="hbuat_...")

details = client.users.get_details()
invoices = client.billing.list_invoices()["invoices"]
raw = client.request("GET", "/balance")  # any endpoint, no /api prefix

for ticket in client.paginate("/tickets", "tickets", per_page=50):
    print(ticket["subject"])
```

## Authentication

```python
# 2. Email + password (lazy login, refresh once on 401)
ote = HiTechCloud(base_url="ote", username="demo@ote.hitechcloud.vn", password="ote-demo-2026")

# 3. Two-factor: supply a code or a handler
client.login("you@example.com", "secret", on_two_factor=lambda challenge: input("Code: "))
```

Personal access tokens (`hbuat_...`) are never refreshed. JWTs from `/login` are refreshed once on `401` via `POST /token`, then the request is retried once.

## Errors and retries

```python
from hitechcloud import HiTechCloudError, RateLimitError, TwoFactorRequiredError

try:
    client.services.get(123)
except RateLimitError as e:
    print("retry after", e.retry_after)
except HiTechCloudError as e:
    print(e.status, e.body)
```

`429` is retried for every method and `502`/`503`/`504`/network errors only for `GET`/`HEAD`, honouring `Retry-After` (else exponential backoff with jitter), at most `maxRetries` times and never waiting longer than the retry-delay cap.

Methods whose endpoint is not part of the User API (`openapi.json`): every `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2` and `VNeIdeKyc` method, and on `CloudInstance` the disk usage, storage, images, add/delete IP, VM rDNS and rebuild-network calls plus `CloudService` VM hostname, are deprecated since 2.3.0: they send no request and fail with `hitechcloud.EndpointNotAvailableError` (a `HiTechCloudError`). See the CHANGELOG for the calls that moved to the spec path (domain sync, email forwarding, availability, DNSSEC, power actions, bandwidth, IP edit).

## Options

`base_url`, `token`, `username`, `password`, `refresh_token`, `two_factor_code`, `on_two_factor`, `timeout` (s, 30), `max_retries` (3), `max_retry_delay` (s, 30), `user_agent`

## Development

```bash
pip install -e ".[dev]"
ruff check .
mypy hitechcloud
pytest
```

The live read-only test runs only when `HITECHCLOUD_TOKEN` or `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD` is set.

## License

MIT
