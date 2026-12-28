> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho Rust

SDK Rust chính thức cho [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Tài liệu: <https://developers.hitechcloud.vn/sdk>

Bất đồng bộ (`reqwest` + `tokio`), có thêm client đồng bộ (blocking) tuỳ chọn. Rust bản stable.

## Cài đặt

```toml
[dependencies]
hitechcloud-sdk = "2.3"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
# Client đồng bộ:
# hitechcloud-sdk = { version = "2.3", features = ["blocking"] }
```

Crate có trên [crates.io](https://crates.io/crates/hitechcloud-sdk); muốn ghim theo tag Git thì dùng:

```toml
hitechcloud-sdk = { git = "https://github.com/hitechcloudvn/hitechcloud-sdk", tag = "v2.3.0" }
```

Thư viện được import với tên `hitechcloud_sdk`.

| Feature | Mặc định | Ý nghĩa |
|---------|----------|---------|
| `default-tls` | có | TLS qua `rustls` (mặc định của reqwest) |
| `native-tls` | không | TLS của hệ điều hành (dùng cùng `default-features = false`) |
| `blocking` | không | `hitechcloud_sdk::blocking::HiTechCloud`, client đồng bộ |

## Base URL

| Preset | URL |
|--------|-----|
| `production` (mặc định) | `https://api.hitechcloud.vn/api` |
| `ote` | `https://ote.hitechcloud.vn/api` (sandbox, tài khoản demo `demo@ote.hitechcloud.vn` / `ote-demo-2026`) |
| `legacy` / `my` | `https://api.hitechcloud.vn/api` (bí danh tương thích của `production`) |

Tiền tố `/api` nằm trong base URL; đường dẫn không lặp lại nó. `https://my.hitechcloud.vn/api` đã đóng với bên ngoài và chuyển hướng 308 sang `https://api.hitechcloud.vn/api`; nhiều thư viện HTTP bỏ header `Authorization` khi theo chuyển hướng, hãy dùng các preset ở trên.
Thông tin xác thực (token, mật khẩu, refresh token) chỉ được gửi qua `https://`, hoặc qua `http://` tới host loopback (`localhost`, `127.0.0.0/8`, `::1`, dùng cho mock cục bộ); với mọi base URL `http://` khác, client trả `Error::Config` thay vì gửi chúng.
Biến môi trường: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`, `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`, `HITECHCLOUD_PASSWORD`.

## Bắt đầu nhanh

Tạo token cá nhân tại my.hitechcloud.vn → **API & MCP**.

```rust,no_run
use hitechcloud_sdk::{HiTechCloud, Method};
use serde_json::json;

#[tokio::main]
async fn main() -> hitechcloud_sdk::Result<()> {
    // 1. Token cá nhân (khuyên dùng): đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
    let client = HiTechCloud::new()?;
    // hoặc chỉ định rõ
    let client = HiTechCloud::builder().base_url("production").token("hbuat_...").build()?;

    let details = client.users.get_details().await?;
    let services = client.services.list(&[("status", "Active")]).await?;
    let vms = client.cloud_instance.list(12345).await?;
    client.cloud_instance.reboot(12345, 678).await?;
    client.support.create_ticket(&json!({"dept_id": 1, "subject": "Hello", "body": "..."})).await?;

    // Gọi endpoint bất kỳ, không có tiền tố /api
    let balance = client.request(Method::GET, "/balance", None::<&()>, &[]).await?;

    // Phân trang (?page=N&perpage=M, trang đếm từ 0)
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

Mọi phương thức trả về `serde_json::Value`; chuyển sang kiểu của bạn bằng `serde_json::from_value`. Body nhận bất kỳ kiểu nào cài `serde::Serialize`.

## Xác thực

```rust,ignore
use hitechcloud_sdk::HiTechCloud;

// 2. Email + mật khẩu: client đăng nhập lười ở lần gọi đầu tiên
let ote = HiTechCloud::builder()
    .sandbox()
    .credentials("demo@ote.hitechcloud.vn", "ote-demo-2026")
    .build()?;

// 3. Hai lớp: handler nhận challenge của máy chủ và trả về mã (hoặc None)
let client = HiTechCloud::builder()
    .credentials("you@example.com", "password")
    .two_factor(|_challenge| Some(read_code()))
    .build()?;
// hoặc truyền mã trực tiếp
client.login_with_code("you@example.com", "password", "123456").await?;
```

Token cá nhân (`hbuat_...`) không bao giờ được làm mới. JWT lấy từ `/login` được làm mới một lần khi gặp `401` qua `POST /token`, rồi yêu cầu được gửi lại một lần. `logout()` xoá token đã lưu.

## Lỗi và thử lại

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

`429` được thử lại với mọi method; `502`/`503`/`504`/lỗi mạng chỉ thử lại với `GET`/`HEAD`/`OPTIONS`; tôn trọng `Retry-After` (nếu không có thì backoff luỹ thừa kèm jitter), tối đa `max_retries` lần và không bao giờ chờ lâu hơn trần thời gian chờ.

Các hàm có endpoint không nằm trong User API (`openapi.json`): toàn bộ `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2`, `VNeIdeKyc`, và ở `CloudInstance` các hàm dung lượng đĩa, storage, images, thêm/xoá IP, rDNS của VM, rebuild network cùng hostname VM của `CloudService`, bị đánh dấu deprecated từ 2.3.0: không gửi request và báo lỗi `Error::EndpointNotAvailable` (invalid arguments such as an unknown power action give `Error::InvalidArgument`). Các hàm đã chuyển sang đúng path của spec (đồng bộ tên miền, chuyển tiếp email, kiểm tra tên miền, DNSSEC, bật/tắt nguồn, băng thông, sửa IP) xem CHANGELOG.

## Client đồng bộ

```rust,ignore
let client = hitechcloud_sdk::blocking::HiTechCloud::new()?; // feature "blocking"
let balance = client.billing.get_balance()?;
let tickets = client.paginate("/tickets", "tickets").collect_all()?;
```

Client này tự chạy một runtime Tokio một luồng: không dùng nó bên trong một runtime bất đồng bộ.

## Tuỳ chọn builder

`base_url`, `sandbox`, `token`, `refresh_token`, `credentials`, `two_factor`, `timeout` (30 s), `max_retries` (3), `retry_base_delay` (500 ms), `max_retry_delay` (30 s), `user_agent`, `http_client`, `ignore_env`; sau đó gọi `build()` hoặc `build_blocking()`.

## Nhóm endpoint

`auth`, `users`, `services`, `domains`, `dns_manage`, `dns`, `ssl`, `billing`, `support`, `contacts`, `cart`, `notifications`, `affiliate`, `affiliates_advanced`, `cloud_gpu`, `virtualizor`, `cloud_service`, `network_services`, `service_status`, `bare_metal`, `collocation`, `vcloudstack`, `hosting`, `location_v2`, `cloud_instance`, `cloud_vm`, `ai_factory`, `passkey_v2`, `email_mfa_v2`, `vneidekyc`, `will_expired`, `url_shortener`, `proxmox_backup`, `ceph_s3`, `pmg`, `proxmox`, `ipam`, `partner` (345 phương thức, cùng tên với các SDK v2 khác).

## Phát triển

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Bài kiểm thử chỉ đọc với API thật (`tests/live.rs`) chỉ chạy khi đặt `HITECHCLOUD_TOKEN` hoặc `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

## Giấy phép

MIT
