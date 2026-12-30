<p align="center"><img src="docs/presentation/images/banner-vi.png" alt="SDK User API HiTechCloud: Dịch vụ, tên miền, DNS, hoá đơn và phiếu hỗ trợ của tài khoản HiTechCloud trong 11 ngôn ngữ"></p>

# SDK User API HiTechCloud

[English](README.md) · **Tiếng Việt**

Thư viện gọi [HiTechCloud User API](https://developers.hitechcloud.vn/user-api), API tài khoản khách hàng gồm 353 thao tác trên 297 đường dẫn, chia thành 51 nhóm. Khách hàng và đối tác dùng để viết script, công cụ nội bộ và tích hợp. Bạn cần token cá nhân tạo tại my.hitechcloud.vn, hoặc dùng tài khoản demo công khai của sandbox OTE.

**Showcase**: [tính năng, luồng xử lý, thành phần](docs/presentation/SHOWCASE.vi.md) · **Bài giới thiệu**: [PowerPoint](docs/presentation/hitechcloud-sdk-vi.pptx), [PDF](docs/presentation/hitechcloud-sdk-vi.pdf)

<p align="center"><img src="docs/presentation/images/features-vi.png" alt="Các SDK v2 có chung: Ba cách đăng nhập; Thử lại có giới hạn; Lỗi có kiểu; Phân trang; Sandbox OTE; Đường dẫn được đối chiếu"></p>

## Cách hoạt động

<p align="center"><img src="docs/presentation/images/flow-vi.png" alt="Tạo token → Đặt biến môi trường → Gọi một nhóm → Xử lý lỗi"></p>

## Base URL và môi trường

[![CI](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/hitechcloud-sdk/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Tài liệu: <https://developers.hitechcloud.vn/sdk>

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

1. **Token cá nhân (khuyên dùng cho script, CI, CLI).** Tạo tại my.hitechcloud.vn, **API & MCP**, rồi `export HITECHCLOUD_TOKEN=hbuat_...`. Gửi dạng `Authorization: Bearer hbuat_...`; không làm mới.
2. **Email và mật khẩu.** `POST /login` trả `{token, refresh}`; SDK đăng nhập khi cần, gặp `401` thì làm mới một lần bằng `POST /token` rồi gửi lại yêu cầu đó một lần.
3. **Xác thực hai lớp.** Nếu phản hồi của máy chủ cho `/login` yêu cầu lớp thứ hai, SDK gọi hàm xử lý của bạn (hoặc dùng mã bạn truyền) và gửi lại đăng nhập kèm mã trong trường `code`/`mfa`. Không có mã thì SDK ném lỗi *TwoFactorRequired* có kiểu, kèm nội dung yêu cầu của máy chủ.

Tài khoản demo OTE công khai (chỉ sandbox): `demo@ote.hitechcloud.vn` / `ote-demo-2026`.

## Thử lại, lỗi và phân trang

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

> **Cài từ GitHub.** Gói npm và PyPI chưa đăng: Node.js cài từ tệp .tgz gắn ở mỗi [GitHub release](https://github.com/hitechcloudvn/hitechcloud-sdk/releases), Python cài từ git tag như dưới đây. PHP (Packagist), Rust (crates.io) và Go (module proxy) lấy từ registry; Java, Kotlin, C# và Ruby có trên GitHub Packages (cần GitHub token) hoặc build từ mã nguồn; Swift và Dart lấy thẳng từ git tag.

### TypeScript / JavaScript

```bash
npm install https://github.com/hitechcloudvn/hitechcloud-sdk/releases/download/v2.3.0/hitechcloud-sdk-2.3.0.tgz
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
pip install "hitechcloud-sdk @ git+https://github.com/hitechcloudvn/hitechcloud-sdk@v2.3.0#subdirectory=sdk/python"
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
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2@v2.3.0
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
hitechcloud-sdk = "2.3"   # features = ["blocking"] cho client đồng bộ
```

```rust
let client = hitechcloud_sdk::HiTechCloud::new()?; // đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
let details = client.users.get_details().await?;
```

### Kotlin (JVM, Android)

```kotlin
implementation("vn.hitechcloud:hitechcloud-sdk-kotlin:2.3.0") // GitHub Packages; xem sdk/kotlin
```

```kotlin
val api = HiTechCloud(HiTechCloudOptions()) // đọc HITECHCLOUD_API_URL và HITECHCLOUD_TOKEN
val details = api.users.getDetails()
```

### Swift (iOS, macOS, Linux)

`Package.swift` nằm ở gốc repo nên SwiftPM lấy gói thẳng theo tag:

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

Java, C# và Ruby theo cùng mô hình; xem từng thư mục trong [`sdk/`](sdk).

### Endpoint không có trong User API

Mọi lời gọi của SDK được CI đối chiếu với [`openapi.json`](openapi.json), bản sao đặc tả production <https://api.hitechcloud.vn/openapi.json> (`tools/check_spec_paths.py`). Từ 2.3.0, các hàm mà endpoint không tồn tại (Proxmox Backup `service/{id}/pbs*`, storage/images/rDNS/hostname/rebuild-network của VM, `EmailMfaV2`, `PasskeyV2`, `Vneidekyc`) giữ nguyên tên nhưng báo lỗi *EndpointNotAvailable* mà không gửi request; xem [CHANGELOG.vi.md](CHANGELOG.vi.md).

## Ngôn ngữ được hỗ trợ

| Ngôn ngữ | Gói | Trạng thái |
|----------|-----|-----------|
| Python | `hitechcloud-sdk` (git tag; PyPI sau) | v2 (thử lại, làm mới, 2FA) |
| TypeScript / Node.js | `hitechcloud-sdk` (tệp .tgz trong release; npm sau) | v2 (thử lại, làm mới, 2FA) |
| PHP | `hitechcloud/sdk` (Composer) | v2 (thử lại, làm mới, 2FA) |
| Go | `github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2` | v2 (thử lại, làm mới, 2FA) |
| Ruby | `hitechcloud` (GitHub Packages / git) | v2 (thử lại, làm mới, 2FA) |
| Java | `vn.hitechcloud:hitechcloud-sdk` (GitHub Packages) | v2 (thử lại, làm mới, 2FA) |
| C# | `HiTechCloud.SDK` (build từ mã nguồn) | v2 (thử lại, làm mới, 2FA) |
| Kotlin | `vn.hitechcloud:hitechcloud-sdk-kotlin` (GitHub Packages) | v2 (thử lại, làm mới, 2FA) |
| Swift | `HiTechCloudSDK` (SwiftPM, root `Package.swift`) | v2 (thử lại, làm mới, 2FA) |
| Rust | `hitechcloud-sdk` (crates.io) | v2 (thử lại, làm mới, 2FA) |
| Dart/Flutter | `hitechcloud_sdk` (git; pub.dev sau) | v2 (thử lại, làm mới, 2FA) |
| R | `hitechcloudsdk` (`sdk/r`) | v1, build từ mã nguồn |
| Julia | `HiTechCloudSDK.jl` | v1, build từ mã nguồn |
| Clojure | `hitechcloud/sdk` (`sdk/clojure`) | v1, build từ mã nguồn |
| OCaml | `hitechcloud-sdk` (`sdk/ocaml`) | v1, build từ mã nguồn |
| Objective-C | HiTechCloudSDK (`sdk/objc`) | v1, build từ mã nguồn |
| Shell (Bash) | `hitechcloud.sh` | v1, build từ mã nguồn |
| PowerShell | `HiTechCloud.SDK` | v1, build từ mã nguồn |
| C (libcurl) | `libhitechcloud` | v1, build từ mã nguồn |

Các ngôn ngữ còn lại (R, Julia, Clojure, OCaml, Objective-C, Shell, PowerShell, C, F#) là **v1, cộng đồng duy trì, không được kiểm trong CI**: không có thử lại/làm mới/2FA, path đã kèm `/api` nên dùng URL gốc không có `/api` (`https://api.hitechcloud.vn`, OTE `https://ote.hitechcloud.vn`, có sẵn preset từ 2.3.0). Tham số path truyền theo tên, ví dụ `id=123` điền vào `{id}`; trước 2.3.0 placeholder bị gửi nguyên văn nên các lời gọi đó hỏng. Nên dùng SDK v2 cho môi trường thật.

## Nhóm API

Sinh từ `openapi.json` (353 thao tác):

| Nhóm | Thao tác |
|------|---------:|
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
python3 tools/check_spec_paths.py   # mọi lời gọi của SDK phải có trong openapi.json
```

Kiểm thử thật (chỉ đọc) chỉ chạy khi có `HITECHCLOUD_TOKEN` (hoặc `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`); CI bỏ qua.

## Đóng góp, nhật ký thay đổi, giấy phép

Xem [CONTRIBUTING.vi.md](CONTRIBUTING.vi.md), [CHANGELOG.vi.md](CHANGELOG.vi.md) và [LICENSE](LICENSE) (MIT).

## Hỗ trợ

Mở phiếu hỗ trợ trên my.hitechcloud.vn, hoặc issue tại <https://github.com/hitechcloudvn/hitechcloud-sdk/issues>. Trạng thái dịch vụ: <https://hitechcloud.vn/trang-thai-dich-vu/>.

## Tài liệu dự án

[Giấy phép](LICENSE) · [Chính sách bảo mật](SECURITY.md) · [Đóng góp](CONTRIBUTING.vi.md) · [Quy tắc ứng xử](CODE_OF_CONDUCT.md) · [Hỗ trợ](SUPPORT.md) · [Nhật ký thay đổi](CHANGELOG.vi.md)
