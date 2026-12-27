> [English](README.md) | **Tiếng Việt**

# HiTechCloud User API SDK

[![CI](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

SDK đa ngôn ngữ chính thức cho [HiTechCloud User API](https://developers.hitechcloud.vn/user-api): dịch vụ, tên miền, DNS, hoá đơn, phiếu hỗ trợ, chứng chỉ SSL và nhiều hơn nữa (348 endpoint, 38 nhóm).

Tài liệu: <https://developers.hitechcloud.vn/sdk>

## Base URL và môi trường

| Preset | Base URL | Dùng cho |
|--------|----------|----------|
| `production` (mặc định) | `https://api.hitechcloud.vn/api` | Tài khoản thật của bạn |
| `ote` | `https://ote.hitechcloud.vn/api` | Sandbox có dữ liệu mẫu (tài khoản demo công khai ở dưới) |
| `legacy` (bí danh `my`) | `https://api.hitechcloud.vn/api` | Giữ để tương thích; giống `production` |

Tiền tố `/api` nằm trong base URL nên đường dẫn endpoint không lặp lại nó: `GET /details` thành `https://api.hitechcloud.vn/api/details`.

> `https://my.hitechcloud.vn/api` đã đóng với bên ngoài và chuyển hướng 308 sang `https://api.hitechcloud.vn/api`; nhiều thư viện HTTP bỏ header `Authorization` khi theo chuyển hướng, hãy dùng các preset ở trên.

Mọi SDK v2 đọc chung các biến môi trường:

| Biến | Ý nghĩa |
|------|---------|
| `HITECHCLOUD_API_URL` | Base URL hoặc tên preset |
| `HITECHCLOUD_TOKEN` | Token cá nhân `hbuat_...` (khuyên dùng) hoặc JWT |
| `HITECHCLOUD_REFRESH_TOKEN` | Refresh token từ `POST /login` (tuỳ chọn) |
| `HITECHCLOUD_USERNAME` / `HITECHCLOUD_PASSWORD` | Đăng nhập email/mật khẩu khi chưa có token |

## Xác thực

1. **Token cá nhân (khuyên dùng cho script, CI, CLI).** Tạo tại my.hitechcloud.vn → **API & MCP**, rồi `export HITECHCLOUD_TOKEN=hbuat_...`. Gửi dạng `Authorization: Bearer hbuat_...`; không làm mới.
2. **Email và mật khẩu.** `POST /login` trả `{token, refresh}`; SDK đăng nhập khi cần, gặp `401` thì làm mới một lần bằng `POST /token` rồi gửi lại yêu cầu đó một lần.
3. **Xác thực hai lớp.** Nếu phản hồi của máy chủ cho `/login` yêu cầu lớp thứ hai, SDK gọi hàm xử lý của bạn (hoặc dùng mã bạn truyền) và gửi lại đăng nhập kèm mã trong trường `code`/`mfa`. Không có mã thì SDK ném lỗi *TwoFactorRequired* có kiểu, kèm nội dung yêu cầu của máy chủ.

Tài khoản demo OTE công khai (chỉ sandbox): `demo@ote.hitechcloud.vn` / `ote-demo-2026`.

## Độ tin cậy có sẵn

1. Thử lại có giới hạn: `429` cho mọi phương thức, `502`/`503`/`504` và lỗi mạng chỉ cho `GET`/`HEAD`; chờ theo `Retry-After`, nếu không có thì backoff mũ kèm jitter; không chờ quá 30 giây (khi đó trả lỗi giới hạn kèm `retryAfter`).
2. Timeout từng yêu cầu (mặc định 30 giây) và `User-Agent: hitechcloud-sdk-<ngôn ngữ>/<phiên bản>`.
3. Lỗi có kiểu, mang mã HTTP và nội dung phản hồi (xác thực, quyền, không tìm thấy, dữ liệu sai, giới hạn, máy chủ, mạng, hai lớp).
4. Hàm phân trang cho endpoint danh sách có `?page=N&perpage=M` (trang đếm từ 0; ví dụ `GET /tickets` trả `{tickets, page: {current, total}}`).

## Bắt đầu nhanh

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

const client = new HiTechCloud(); // đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
const { services } = await client.services.list();
for await (const ticket of client.paginate("/tickets", { itemsKey: "tickets", perPage: 50 })) {
  console.log(ticket);
}

// Sandbox với tài khoản demo công khai
const ote = new HiTechCloud({ baseUrl: "ote", username: "demo@ote.hitechcloud.vn", password: "ote-demo-2026" });
```

### Python

```bash
pip install hitechcloud-sdk
```

```python
from hitechcloud import HiTechCloud

client = HiTechCloud()  # đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
print(client.billing.get_balance())
for ticket in client.paginate("/tickets", "tickets", per_page=50):
    print(ticket["subject"])
```

### Go

```bash
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2
```

```go
client, err := hitechcloud.NewClient() // đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
if err != nil { log.Fatal(err) }
details, err := client.Users.GetDetails()
```

### PHP

```bash
composer require hitechcloud/sdk
```

```php
$client = new HiTechCloud\SDK\HiTechCloud(); // đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
$services = $client->services->list();
```

### Rust

```toml
hitechcloud-sdk = "2.1"   # features = ["blocking"] cho client đồng bộ
```

```rust
let client = hitechcloud_sdk::HiTechCloud::new()?; // đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
let details = client.users.get_details().await?;
```

### Kotlin (JVM, Android)

```kotlin
implementation("vn.hitechcloud:hitechcloud-sdk-kotlin:2.2.0") // GitHub Packages; xem sdk/kotlin
```

```kotlin
val api = HiTechCloud(HiTechCloudOptions()) // đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
val details = api.users.getDetails()
```

### Swift (iOS, macOS, Linux)

`Package.swift` nằm ở gốc repo nên SwiftPM lấy gói thẳng theo tag:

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

Java, C# và Ruby theo cùng mô hình; xem từng thư mục trong [`sdk/`](sdk).

## Ngôn ngữ được hỗ trợ

| Ngôn ngữ | Gói | Trạng thái |
|----------|-----|-----------|
| Python | `hitechcloud-sdk` (PyPI) | ✅ v2 (thử lại, làm mới, 2FA) |
| TypeScript / Node.js | `hitechcloud-sdk` (npm) | ✅ v2 (thử lại, làm mới, 2FA) |
| PHP | `hitechcloud/sdk` (Composer) | ✅ v2 (thử lại, làm mới, 2FA) |
| Go | `github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2` | ✅ v2 (thử lại, làm mới, 2FA) |
| Ruby | `hitechcloud` (RubyGems) | ✅ v2 (thử lại, làm mới, 2FA) |
| Java | `vn.hitechcloud:hitechcloud-sdk` (Maven) | ✅ v2 (thử lại, làm mới, 2FA) |
| C# | `HiTechCloud.SDK` (NuGet) | ✅ v2 (thử lại, làm mới, 2FA) |
| Kotlin | `vn.hitechcloud:hitechcloud-sdk-kotlin` (Maven) | ✅ v2 (retry, refresh, 2FA) |
| Swift | `HiTechCloudSDK` (SwiftPM, root `Package.swift`) | ✅ v2 (retry, refresh, 2FA) |
| Rust | `hitechcloud-sdk` (crates.io) | ✅ v2 (thử lại, làm mới, 2FA) |
| Dart/Flutter | `hitechcloud_sdk` (pub.dev) | ✅ v2 (retry, refresh, 2FA) |
| R | `hitechcloudsdk` (CRAN) | ✅ |
| Julia | `HiTechCloudSDK.jl` | ✅ |
| Clojure | `hitechcloud/sdk` (Clojars) | ✅ |
| OCaml | `hitechcloud-sdk` (opam) | ✅ |
| Objective-C | HiTechCloudSDK (CocoaPods) | ✅ |
| Shell (Bash) | `hitechcloud.sh` | ✅ |
| PowerShell | `HiTechCloud.SDK` | ✅ |
| C (libcurl) | `libhitechcloud` | ✅ |

Các ngôn ngữ còn lại là bản chuyển thể giao diện v1; đường dẫn endpoint có thể còn tiền tố `/api` cũ (dùng chúng với URL `https://my.hitechcloud.vn` không kèm `/api`, hoặc ưu tiên một SDK v2).

## Nhóm API

| Nhóm | Endpoint | Mô tả |
|------|----------|-------|
| Xác thực tài khoản | 6 | Đăng nhập, đăng xuất, làm mới token, đăng ký |
| Hồ sơ người dùng | 3 | Xem/cập nhật thông tin tài khoản, nhật ký |
| Tiếp thị liên kết (Affiliate) | 6 | Tổng quan, chiến dịch, hoa hồng, chi trả |
| Thanh toán & Hợp đồng | 6 | Số dư, hóa đơn, phương thức thanh toán |
| Hỗ trợ | 13 | Phiếu hỗ trợ, phòng ban, tin tức, kho kiến thức |
| Liên hệ | 5 | CRUD liên hệ, phân quyền |
| Miền (Domains) | 25 | WHOIS, nameserver, EPP, đăng ký miền |
| Quản lý DNS | 10 | Bản ghi DNS, DNSSEC, đăng ký nameserver |
| Chứng chỉ SSL | 6 | Danh sách, đặt mua, tải chứng chỉ |
| Dịch vụ | 9 | Danh sách, chi tiết, hủy, gia hạn, chu kỳ thanh toán |
| Giỏ hàng | 6 | Danh mục, sản phẩm, đơn hàng, báo giá |
| DNS | 8 | Quản lý vùng DNS và bản ghi |
| Thông báo | 3 | Thông báo cổng thông tin |
| Dịch vụ Virtualizor | 4 | Tạm ngưng, mở lại, dựng lại VM, khóa SSH |
| Cloud GPU | 6 | Khởi động lại, bật, tắt VM, quy tắc tường lửa |

## Công cụ liên quan

| Công cụ | Ở đâu |
|---------|-------|
| Tài liệu SDK | <https://developers.hitechcloud.vn/sdk> |
| Tham chiếu User API | <https://developers.hitechcloud.vn/user-api> |
| CLI `hitechcloud` | [hitechcloudvn/hitechcloud-cli](https://github.com/hitechcloudvn/hitechcloud-cli) · <https://developers.hitechcloud.vn/cli> |
| MCP cho trợ lý AI (Claude, ChatGPT, Cursor, VS Code...) | `https://mcp.hitechcloud.vn/mcp` · <https://developers.hitechcloud.vn/ket-noi-mcp> |
| Plugin Claude Code và Agent Skills | [hitechcloudvn/hitechcloud-skills](https://github.com/hitechcloudvn/hitechcloud-skills) · <https://developers.hitechcloud.vn/claude-plugin> |
| Tiện ích VS Code | [hitechcloudvn/hitechcloud-vscode](https://github.com/hitechcloudvn/hitechcloud-vscode) · <https://developers.hitechcloud.vn/vscode> |

Các thư mục [`skills/`](skills), [`agents/`](agents) và [`mcp/`](mcp) trong kho này được giữ để tham khảo; phần phát triển mới nằm ở các kho trên.

## Phát triển

```bash
cd sdk/nodejs && npm install && npm run lint && npm test
cd sdk/python && pip install -e ".[dev]" && ruff check . && pytest
cd sdk/go && go vet ./... && go test ./...
cd sdk/php && composer install && vendor/bin/phpunit
cd sdk/rust && cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --all-features
```

Kiểm thử thật (chỉ đọc) chỉ chạy khi có `HITECHCLOUD_TOKEN` (hoặc `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`); CI bỏ qua.

## Đóng góp, nhật ký thay đổi, giấy phép

Xem [CONTRIBUTING.vi.md](CONTRIBUTING.vi.md), [CHANGELOG.vi.md](CHANGELOG.vi.md) và [LICENSE](LICENSE) (MIT).

## Hỗ trợ

Mở phiếu hỗ trợ trên my.hitechcloud.vn, hoặc issue tại <https://github.com/hitechcloudvn/hitechcloud-sdk/issues>. Trạng thái dịch vụ: <https://hitechcloud.vn/trang-thai-dich-vu/>.
