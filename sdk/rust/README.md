> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud SDK for Rust

Official Rust SDK for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Docs: <https://developers.hitechcloud.vn/sdk>

Async (`reqwest` + `tokio`), with an optional blocking client. Stable Rust.

## Installation

```toml
[dependencies]
hitechcloud-sdk = "2.3"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
# Blocking client:
# hitechcloud-sdk = { version = "2.3", features = ["blocking"] }
```

The crate is on [crates.io](https://crates.io/crates/hitechcloud-sdk); to pin a Git tag instead:

```toml
hitechcloud-sdk = { git = "https://github.com/hitechcloudvn/hitechcloud-sdk", tag = "v2.3.0" }
```

The library is imported as `hitechcloud_sdk`.

| Feature | Default | Meaning |
|---------|---------|---------|
| `default-tls` | yes | TLS through `rustls` (reqwest default) |
| `native-tls` | no | System TLS (use with `default-features = false`) |
| `blocking` | no | `hitechcloud_sdk::blocking::HiTechCloud`, a synchronous client |

## Base URL

| Preset | URL |
|--------|-----|
| `production` (default) | `https://api.hitechcloud.vn/api` |
| `ote` | `https://ote.hitechcloud.vn/api` (sandbox, demo `demo@ote.hitechcloud.vn` / `ote-demo-2026`) |
| `legacy` / `my` | `https://api.hitechcloud.vn/api` (compatibility alias of `production`) |

The `/api` prefix is part of the base URL; paths never repeat it. `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`; HTTP clients often drop `Authorization` on redirects, so use the presets above.
Credentials (token, password, refresh token) are sent only over `https://`, or over `http://` to a loopback host (`localhost`, `127.0.0.0/8`, `::1`, for local mocks); any other `http://` base URL makes the client return `Error::Config` instead of sending them.
Environment: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`, `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`, `HITECHCLOUD_PASSWORD`.

## Quick start

Create a personal access token at my.hitechcloud.vn → **API & MCP**.

```rust,no_run
use hitechcloud_sdk::{HiTechCloud, Method};
use serde_json::json;

#[tokio::main]
async fn main() -> hitechcloud_sdk::Result<()> {
    // 1. Personal access token (recommended): reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
    let client = HiTechCloud::new()?;
    // or explicitly
    let client = HiTechCloud::builder().base_url("production").token("hbuat_...").build()?;

    let details = client.users.get_details().await?;
    let services = client.services.list(&[("status", "Active")]).await?;
    let vms = client.cloud_instance.list(12345).await?;
    client.cloud_instance.reboot(12345, 678).await?;
    client.support.create_ticket(&json!({"dept_id": 1, "subject": "Hello", "body": "..."})).await?;

    // Any endpoint, no /api prefix
    let balance = client.request(Method::GET, "/balance", None::<&()>, &[]).await?;

    // Pagination (?page=N&perpage=M, pages count from 0)
    let mut pages = client.paginate("/tickets", "tickets").per_page(50);
    while let Some(items) = pages.next_page().await? {
        for ticket in items {
            println!("{}", ticket["subject"]);
        }
    }
    println!("{details} {services} {vms} {balance}");
    Ok(())
}
```

Every method returns `serde_json::Value`; convert it with `serde_json::from_value` into your own types. Bodies accept anything that implements `serde::Serialize`.

## Authentication

```rust,ignore
use hitechcloud_sdk::HiTechCloud;

// 2. Email + password: the client logs in lazily on the first call
let ote = HiTechCloud::builder()
    .sandbox()
    .credentials("demo@ote.hitechcloud.vn", "ote-demo-2026")
    .build()?;

// 3. Two-factor: the handler receives the server challenge and returns a code (or None)
let client = HiTechCloud::builder()
    .credentials("you@example.com", "password")
    .two_factor(|_challenge| Some(read_code()))
    .build()?;
// or pass the code directly
client.login_with_code("you@example.com", "password", "123456").await?;
```

Personal access tokens (`hbuat_...`) are never refreshed. JWTs from `/login` are refreshed once on `401` via `POST /token`, then the request is retried once. `logout()` clears the stored tokens.

## Errors and retries

```rust,ignore
use hitechcloud_sdk::{Error, ErrorKind};

match client.services.get(1).await {
    Ok(service) => println!("{service}"),
    Err(Error::TwoFactorRequired(e)) => println!("2FA needed: {}", e.data),
    Err(err) if err.kind() == Some(ErrorKind::RateLimit) => {
        println!("retry after {:?} s", err.retry_after())
    }
    Err(Error::Api(e)) => println!("HTTP {} {:?} {} {}", e.status, e.code, e.message, e.body),
    Err(Error::Network { timeout, message, .. }) => println!("network (timeout={timeout}): {message}"),
    Err(err) => println!("{err}"),
}
```

`ErrorKind`: `Authentication` (401), `Authorization` (403), `NotFound` (404), `Validation` (400/422), `RateLimit` (429), `Server` (5xx), `Other`.

`429` is retried for every method and `502`/`503`/`504`/network errors only for `GET`/`HEAD`/`OPTIONS`, honouring `Retry-After` (else exponential backoff with jitter), at most `max_retries` times and never waiting longer than the retry-delay cap.

Methods whose endpoint is not part of the User API (`openapi.json`): every `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2` and `VNeIdeKyc` method, and on `CloudInstance` the disk usage, storage, images, add/delete IP, VM rDNS and rebuild-network calls plus `CloudService` VM hostname, are deprecated since 2.3.0: they send no request and fail with `Error::EndpointNotAvailable` (invalid arguments such as an unknown power action give `Error::InvalidArgument`). See the CHANGELOG for the calls that moved to the spec path (domain sync, email forwarding, availability, DNSSEC, power actions, bandwidth, IP edit).

## Blocking client

```rust,ignore
let client = hitechcloud_sdk::blocking::HiTechCloud::new()?; // feature "blocking"
let balance = client.billing.get_balance()?;
let tickets = client.paginate("/tickets", "tickets").collect_all()?;
```

It runs its own single-threaded Tokio runtime: do not use it inside an async runtime.

## Builder options

`base_url`, `sandbox`, `token`, `refresh_token`, `credentials`, `two_factor`, `timeout` (30 s), `max_retries` (3), `retry_base_delay` (500 ms), `max_retry_delay` (30 s), `user_agent`, `http_client`, `ignore_env`; then `build()` or `build_blocking()`.

## Endpoint groups

`auth`, `users`, `services`, `domains`, `dns_manage`, `dns`, `ssl`, `billing`, `support`, `contacts`, `cart`, `notifications`, `affiliate`, `affiliates_advanced`, `cloud_gpu`, `virtualizor`, `cloud_service`, `network_services`, `service_status`, `bare_metal`, `collocation`, `vcloudstack`, `hosting`, `location_v2`, `cloud_instance`, `cloud_vm`, `ai_factory`, `passkey_v2`, `email_mfa_v2`, `vneidekyc`, `will_expired`, `url_shortener`, `proxmox_backup`, `ceph_s3`, `pmg`, `proxmox`, `ipam`, `partner` (345 methods, same names as the other v2 SDKs).

## Development

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

The live read-only test (`tests/live.rs`) calls the API only when `HITECHCLOUD_TOKEN` or `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD` is set.

## License

MIT
