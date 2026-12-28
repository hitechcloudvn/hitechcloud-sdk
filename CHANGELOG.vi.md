> [English](CHANGELOG.md) | **Tiếng Việt**

# Nhật ký thay đổi

Mọi thay đổi đáng chú ý của HiTechCloud SDK sẽ được ghi lại trong tệp này.

Định dạng dựa trên [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
và dự án tuân theo [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.3.0] - 2026-12-29

### Sửa lỗi
- Mọi lời gọi của SDK nay khớp đặc tả User API production. `openapi.json` được thay bằng bản sao <https://api.hitechcloud.vn/openapi.json> (Swagger 2.0, 297 path / 353 thao tác; file cũ là bản OpenAPI 3.0 viết tay 88 path), và bước CI mới `tools/check_spec_paths.py` báo lỗi khi bất kỳ SDK nào (cả 20 ngôn ngữ) hoặc `mcp/server.js` gọi path/method không có trong đó.
- Đổi sang đúng spec ở mọi ngôn ngữ: đồng bộ tên miền `POST /domain/{id}/sync`; chuyển tiếp e-mail `/domain/{id}/emforwarding`; kiểm tra tên miền `POST /domain/lookup` với `{"name": ...}`; thêm DNSSEC `PUT /domain/{id}/dnssec`, xoá `DELETE /domain/{id}/dnssec/{key}` (thiếu key = lỗi tham số, không gửi request); sửa IP bare metal `POST /service/{id}/ips/{ip}`; nguồn `POST /service/{id}/poweron|poweroff|reboot` (bí danh on/start, off/stop/shutdown, restart/reset; giá trị khác = lỗi tham số); biểu đồ băng thông `GET /service/{id}/bandwidth`; IP theo interface `GET /service/{id}/vms/{vm}/ips?iface=...`; cập nhật template AI Factory (Java/C#/Ruby) `POST /service/{id}/templates/{tid}/update`.
- SDK v1 (C, Clojure, F#, Julia, Objective-C, OCaml, PowerShell, R, Shell): placeholder như `{id}` nay được điền từ tham số cùng tên (trước đây gửi nguyên văn); thiếu giá trị là lỗi phía client. Thêm preset URL OTE. Một số bản không biên dịch/nạp được (C, F#, `deps.edn` Clojure, Julia, tên module OCaml, header Objective-C, scope module PowerShell) đã được sửa, nhưng vẫn do cộng đồng duy trì và không kiểm trong CI.
- `mcp/server.js`: start/stop dùng `poweron`/`poweroff`, vùng DNS dùng `GET /dns` (1.0.1).
- Phiên bản thống nhất 2.3.0 ở mọi gói (Go, Python, Node.js, Rust, Java, C#, Ruby, PHP vẫn ghi 2.1.0 ở tag v2.2.0).

### Ngừng hỗ trợ
- Các hàm mà endpoint không có trong User API giữ nguyên tên và chữ ký nhưng báo lỗi mới *EndpointNotAvailable* (`EndpointNotAvailableError` / `EndpointNotAvailableException`, Go `ErrEndpointNotAvailable`, Rust `Error::EndpointNotAvailable`, Swift `.endpointNotAvailable`) mà không gửi request: toàn bộ `ProxmoxBackup` (`service/{id}/pbs*`), `EmailMfaV2`, `PasskeyV2`, `Vneidekyc`; ở CloudInstance: dung lượng đĩa, liệt kê/đổi cỡ storage, liệt kê/tạo image, thêm/xoá IP VM, đọc/ghi rDNS VM (dùng rDNS của NetworkServices trên `service/{id}/rdns`) và rebuild network; `setHostname` VM của CloudService (dùng `setHostname` của BareMetal trên `service/{id}/hostname`). Trước đây các hàm này nhận 404.

### Thay đổi
- Hướng dẫn cài: gói npm và PyPI chưa đăng, nên Node.js cài từ `hitechcloud-sdk-<version>.tgz` gắn vào GitHub Release (job `assets` mới trong `release.yml`, gắn cả sdist/wheel Python) và Python cài từ git tag; Java/Kotlin từ GitHub Packages, C# build từ mã nguồn, Ruby từ git. Bảng "Nhóm API" trong README sinh từ spec.
- Java: thêm `deleteDnssec(id, key)`; `deleteDnssec(id)` ngừng hỗ trợ. C#: `DeleteDnssecAsync` nhận `key` tuỳ chọn, `data` của `PowerAsync` thành tuỳ chọn. Python `delete_dnssec_record` nhận `key` tuỳ chọn. Ruby `delete_dnssec(id, key = nil)`. Swift: thêm case `HiTechCloudError.Kind.endpointNotAvailable` (câu `switch` vét cạn cần thêm).

## [2.2.0] - 2026-12-27

### Thêm mới
- SDK Kotlin v2 (`sdk/kotlin`, `vn.hitechcloud:hitechcloud-sdk-kotlin`): JVM 8+ và Android, coroutines (`suspend`), kết quả `JsonObject` của kotlinx.serialization, truyền tải OkHttp (thay được qua `HttpEngine`), phân trang bằng `Flow`. Đăng lên GitHub Packages bằng `GITHUB_TOKEN`, lên Maven Central khi có secret `MAVEN_CENTRAL_*` / `MAVEN_GPG_*`.
- SDK Swift v2 (`sdk/swift`, product `HiTechCloudSDK`): async/await trên `URLSession` (thay được qua `HTTPTransport`), không phụ thuộc gói ngoài, iOS 15+, macOS 12+, tvOS 15+, watchOS 8+ và Linux; `Session` là actor; phân trang bằng `AsyncThrowingStream`. `Package.swift` chuyển lên gốc repo để SwiftPM lấy gói theo tag git.
- SDK Dart v2 (`sdk/dart`, `hitechcloud_sdk`): Dart thuần trên `package:http`, null safety, dùng được với Flutter (kể cả web); phân trang bằng `Stream`. Tự đăng pub.dev khi biến `PUB_DEV_ENABLED` là `true`.
- Cả ba ngang các SDK v2 khác: preset base URL và biến môi trường `HITECHCLOUD_*`, token cá nhân (`hbuat_...`, không làm mới) hoặc JWT với đăng nhập lười bằng email/mật khẩu, mã hoặc hàm xử lý xác thực hai lớp, làm mới một lần qua `POST /token` khi gặp `401` rồi gọi lại một lần, thử lại có giới hạn (`429` mọi phương thức; `502`/`503`/`504` và lỗi mạng chỉ GET/HEAD; tôn trọng `Retry-After` tối đa 30 giây), lỗi có kiểu. Đủ 345 phương thức, cùng tên với các SDK v2 khác.
- Test đơn vị với lớp HTTP giả, mỗi endpoint một lần gọi; job CI `kotlin` (Gradle, JDK 17 và 21), `swift-macos`, `swift-linux`, `dart`.

### Thay đổi
- Kotlin, Swift và Dart thay các bản khung chưa hoàn thiện trước đây (mọi gói ba ngôn ngữ này mang số 2.2.0). Các ngôn ngữ khác giữ nguyên 2.1.0.

## [2.1.0] - 2026-12-27

### Thêm mới
- PHP: thêm `composer.json` ở gốc repo để cài `hitechcloud/sdk` từ Packagist (`composer require hitechcloud/sdk`). Mọi gói ngôn ngữ đều mang phiên bản 2.1.0.
- SDK Rust v2 (`sdk/rust`) ngang hàng các SDK v2 khác: client bất đồng bộ trên `reqwest` + `tokio`, feature tuỳ chọn `blocking` (`hitechcloud_sdk::blocking::HiTechCloud`), body dùng `serde`, lỗi dùng `thiserror`. Preset base URL (`production`, `ote`, `legacy`/`my`) và các biến môi trường `HITECHCLOUD_*` chung; token cá nhân (`hbuat_...`) hoặc JWT với đăng nhập email/mật khẩu lười, làm mới một lần qua `POST /token` khi gặp `401` rồi gửi lại một lần; handler hoặc mã hai lớp, lỗi `Error::TwoFactorRequired` mang challenge của máy chủ; thử lại có giới hạn (`429` cho mọi phương thức, `502`/`503`/`504` và lỗi mạng chỉ cho phương thức idempotent, theo `Retry-After` tối đa 30 giây, backoff mũ kèm jitter); lỗi có kiểu gồm status, code, message và body; `Paginator`; hàm `request` tổng quát. Cả 345 phương thức cùng tên với các SDK v2 khác.
- Test đơn vị Rust với máy chủ HTTP giả lập (wiremock) và test thật chỉ đọc tuỳ chọn; job CI `rust` (`cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`); job phát hành `crates` chỉ đăng lên crates.io khi có secret `CARGO_REGISTRY_TOKEN`.

### Thay đổi
- Rust (phá vỡ tương thích): crate đổi tên `hitechcloud_sdk` → `hitechcloud-sdk` (thư viện vẫn import là `hitechcloud_sdk`), phiên bản 2.1.0. `Client::new(base_url, token, timeout, retries)` được thay bằng `HiTechCloud::new()` / `HiTechCloud::builder()`; phương thức resource nhận tham số đường dẫn và body có kiểu, đường dẫn endpoint không còn `/api` (base URL mặc định nay là `https://api.hitechcloud.vn/api` thay vì `https://api.hitechcloud.vn`).

### Bảo mật
- Rust: thông tin xác thực (token, mật khẩu, refresh token) không bao giờ được gửi qua `http://` thường, trừ host loopback (`localhost`, `127.0.0.0/8`, `::1`); client trả `Error::Config` thay vì gửi. Thông tin đăng nhập dùng trong test được sinh lúc chạy.

### Sửa lỗi
- Rust: tham số đường dẫn bị gửi nguyên chữ (`/service/{id}`), body và tham số truy vấn bị bỏ qua, mã lỗi HTTP không được báo thành lỗi.
- PHP: các hàm resource nhận ID tên miền, chứng chỉ, hoá đơn, liên hệ, thông báo, trạng thái, liên kết, tỉnh hoặc mục sắp hết hạn nay đưa đúng ID đó vào đường dẫn (trước dùng biến `$serviceId` không tồn tại, gửi ra kiểu `PUT /domain//ns`). Khớp đặc tả cho `Domains::sync` (POST), `Domains::checkAvailability` (`POST /domain/lookup`), chuyển tiếp email (`/emforwarding`), thêm DNSSEC (PUT) và xoá (`/dnssec/{key}`), `BareMetal::powerAction` (`POST /service/{id}/reboot|poweroff|poweron`). Thêm test hồi quy `ResourcePathsTest`.
- Preset base URL nay gồm tiền tố `/api` mà cổng công khai phục vụ: `production` = `https://api.hitechcloud.vn/api`, `ote` = `https://ote.hitechcloud.vn/api` (TypeScript/JavaScript, Python, Go, PHP, Java, C#, Ruby). Đường dẫn endpoint giữ nguyên (`GET /details`).
- `legacy` / `my` nay là bí danh tương thích của `production`: `https://my.hitechcloud.vn/api` đã đóng với bên ngoài và chuyển hướng 308 sang `https://api.hitechcloud.vn/api`.
- README: bỏ ghi chú tạm "dùng `HITECHCLOUD_API_URL=https://my.hitechcloud.vn/api`"; `api.hitechcloud.vn` và `ote.hitechcloud.vn` đã chạy.

## [2.0.0] - 2026-12-27

### Thay đổi phá vỡ tương thích
- Đường dẫn endpoint không còn tiền tố `/api` trong SDK TypeScript/JavaScript, Python, Go, PHP, Java, C# và Ruby. Base URL quyết định: preset `production` (`https://api.hitechcloud.vn`, mặc định), `ote` (`https://ote.hitechcloud.vn`) và `legacy`/`my` (`https://my.hitechcloud.vn/api`). Nếu trước đây bạn truyền base URL tuỳ chỉnh như `https://my.hitechcloud.vn`, nay hãy truyền `https://my.hitechcloud.vn/api` (hoặc `legacy`).
- SDK Node.js viết lại bằng TypeScript strict; phát hành `dist/` kèm khai báo kiểu, dùng `fetch` có sẵn (Node.js 18+) và bỏ phụ thuộc `axios`. Hàm khởi tạo không còn gửi yêu cầu: đăng nhập bằng mật khẩu diễn ra ở lần gọi đầu tiên.
- Lớp lỗi có `status` và `body` (giữ `statusCode`/`data` làm bí danh nếu trước đây có); 400 nay là lỗi dữ liệu không hợp lệ; lỗi giới hạn chỉ báo `retryAfter` khi máy chủ gửi.
- Python yêu cầu 3.10+ (3.9 hết vòng đời từ 10/2025), PHP 8.1+, Ruby 3.0+; gói Node.js yêu cầu 18+.
- `auth.login` gửi `username` (không phải `email`) đúng như API; `auth.refreshToken` gửi refresh token.

### Thêm mới
- Preset base URL và biến môi trường chung cho mọi SDK v2: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`, `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`, `HITECHCLOUD_PASSWORD`.
- Token cá nhân (`hbuat_...`) là cách xác thực khuyên dùng; đăng nhập JWT tự làm mới khi gặp `401` (một lần, rồi gửi lại yêu cầu một lần); bước xác thực hai lớp tổng quát theo phản hồi của máy chủ (gửi mã trong `code`/`mfa`), có lỗi *TwoFactorRequired* riêng; đăng xuất xoá token đã lưu.
- Thử lại có giới hạn: `429` cho mọi phương thức, `502`/`503`/`504` và lỗi mạng chỉ cho GET/HEAD; theo `Retry-After`, nếu không có thì backoff mũ kèm jitter; không chờ quá mức trần (30 giây).
- `User-Agent: hitechcloud-sdk-<ngôn ngữ>/<phiên bản>`, timeout từng yêu cầu, lỗi mạng/timeout có kiểu.
- Hàm phân trang (TS, Python, Go, PHP) cho danh sách `?page=N&perpage=M` (trang đếm từ 0, dừng theo `page.total`).
- Hàm gọi tổng quát `request`/`Do` cho mọi endpoint; test đơn vị (HTTP giả lập) cho base URL, thử lại, làm mới token và 2FA ở cả bảy SDK; test thật chỉ đọc, tuỳ chọn, chạy khi có biến môi trường.
- CI: kiểm tra lint/kiểu (eslint + tsc, ruff + mypy, go vet), job phát hành npm, PyPI, Packagist, NuGet, RubyGems, Maven Central chỉ chạy khi có secret tương ứng.
- Ghi chú trỏ `skills/` và `agents/` sang `hitechcloudvn/hitechcloud-skills`, và `mcp/` sang MCP chính thức `https://mcp.hitechcloud.vn/mcp`.

### Sửa lỗi
- Resource Node.js bỏ qua tham số đường dẫn (gửi nguyên chữ `{id}`), tham số truy vấn và một số body; toàn bộ 345 phương thức được sinh lại.
- Định dạng đường dẫn Java (`String.format("%id")`) và C# (`string.Format("{id}")`) ném lỗi khi chạy ở mọi phương thức có tham số đường dẫn.
- Resource Ruby truyền body theo vị trí vào hàm HTTP chỉ nhận keyword (`ArgumentError`).
- Các phương thức `auth` của PHP không gửi body; đăng nhập Go gửi `email` thay vì `username`.
- Ví dụ README dùng mật khẩu demo OTE cũ; nay dùng biến môi trường hoặc tài khoản demo công khai `demo@ote.hitechcloud.vn` / `ote-demo-2026`. Liên kết tài liệu trỏ về developers.hitechcloud.vn.

## [1.3.0] - 2026-11-16

### Thêm
- Chuẩn hoá song ngữ Việt/Anh trên toàn bộ kho lưu trữ (README, tài liệu, hướng dẫn, tài liệu SDK, ví dụ, agent, skill)
- Pipeline CI/CD GitLab (`.gitlab-ci.yml`) với kiểm thử và phát hành theo tag
- `workflow_dispatch` cho workflow Release để phát hành cho các tag đã có
- README còn thiếu cho SDK C# (`sdk/csharp/README.md` + `README.vi.md`)
- Chú thích code song ngữ trong các ví dụ

### Sửa
- Ghim `maven-resources-plugin` phiên bản `3.3.1` trong `sdk/java/pom.xml` (phiên bản mặc định `3.5.0` không tồn tại trên Maven Central) — khôi phục job CI Java
- Sửa đường dẫn phát triển trong README (`cd sdk/python`, `cd sdk/nodejs`)
- Sửa lề block-scalar YAML trong `.gitlab-ci.yml` khiến pipeline GitLab không tạo được job

## [1.2.0] - 2026-11-15

### Thay đổi
- Chuyển kho lưu trữ sang tổ chức `hitechcloudvn` trên GitHub và GitLab
- Chuẩn hoá đường dẫn module Go thành `github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2`
- Trỏ tham chiếu SDK Julia, Objective-C và Swift về monorepo
- Chuẩn hoá tác giả commit thành Nguyễn Thanh An (thanhan92f1)

## [1.1.0] - 2026-11-15

### Thay đổi
- Đồng bộ mã nguồn User API mới nhất
- Thêm theo dõi artifact build cho pipeline phát hành

## [1.0.0] - 2024-12-01

### Thêm
- Phát hành đầu tiên với 7 SDK ngôn ngữ (Python, Node.js, PHP, Go, Ruby, Java, C#)
- 39 module tài nguyên bao phủ toàn bộ endpoint User API
- Đặc tả OpenAPI 3.0
- Tài liệu đầy đủ
- Pipeline CI/CD cho mọi ngôn ngữ
- Ví dụ cho mọi ngôn ngữ được hỗ trợ
- Cấu hình agent và máy chủ MCP

[1.3.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/hitechcloudvn/hitechcloud-sdk/releases/tag/v1.0.0
