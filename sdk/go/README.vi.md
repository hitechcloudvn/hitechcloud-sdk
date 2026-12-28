> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho Go

SDK Go chính thức cho [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Tài liệu: <https://developers.hitechcloud.vn/sdk>

Go 1.21+, chỉ dùng thư viện chuẩn.

## Cài đặt

```bash
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2@v2.3.0
```

## Base URL

| Preset | URL |
|--------|-----|
| `production` (mặc định) | `https://api.hitechcloud.vn/api` |
| `ote` | `https://ote.hitechcloud.vn/api` (sandbox, tài khoản demo `demo@ote.hitechcloud.vn` / `ote-demo-2026`) |
| `legacy` / `my` | `https://api.hitechcloud.vn/api` (bí danh tương thích của `production`) |

Tiền tố `/api` nằm trong base URL; đường dẫn không lặp lại nó. `https://my.hitechcloud.vn/api` đã đóng với bên ngoài và chuyển hướng 308 sang `https://api.hitechcloud.vn/api`; nhiều thư viện HTTP bỏ header `Authorization` khi theo chuyển hướng, hãy dùng các preset ở trên.
Biến môi trường: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`, `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`, `HITECHCLOUD_PASSWORD`.

## Bắt đầu nhanh

Tạo token cá nhân tại my.hitechcloud.vn → **API & MCP**.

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

## Xác thực

```go
// 2. Email + password (WithEmail logs in immediately; env credentials log in lazily)
ote, err := hitechcloud.NewClient(hitechcloud.WithSandbox(), hitechcloud.WithEmail("demo@ote.hitechcloud.vn", "ote-demo-2026"))

// 3. Two-factor
client, err = hitechcloud.NewClient(hitechcloud.WithTwoFactor(func(challenge map[string]interface{}) (string, error) {
	return readCode()
}))
```

Token cá nhân (`hbuat_...`) không bao giờ được làm mới. JWT từ `/login` được làm mới một lần khi gặp `401` qua `POST /token`, rồi yêu cầu được gửi lại một lần. Bước 2FA được xử lý theo phản hồi của máy chủ (gửi lại mã trong `code`/`mfa`).

## Lỗi và thử lại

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

`429` được thử lại cho mọi phương thức, `502`/`503`/`504`/lỗi mạng chỉ cho `GET`/`HEAD`, theo `Retry-After` (nếu không có thì backoff mũ kèm jitter), tối đa `maxRetries` lần và không chờ quá mức trần.

Các hàm có endpoint không nằm trong User API (`openapi.json`): toàn bộ `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2`, `VNeIdeKyc`, và ở `CloudInstance` các hàm dung lượng đĩa, storage, images, thêm/xoá IP, rDNS của VM, rebuild network cùng hostname VM của `CloudService`, bị đánh dấu deprecated từ 2.3.0: không gửi request và báo lỗi `*hitechcloud.EndpointNotAvailableError` (`errors.Is(err, hitechcloud.ErrEndpointNotAvailable)`). Các hàm đã chuyển sang đúng path của spec (đồng bộ tên miền, chuyển tiếp email, kiểm tra tên miền, DNSSEC, bật/tắt nguồn, băng thông, sửa IP) xem CHANGELOG.

## Tuỳ chọn

`WithBaseURL`, `WithSandbox`, `WithToken`, `WithRefreshToken`, `WithEmail`, `WithTwoFactor`, `WithTimeout` (30s), `WithMaxRetries` (3), `WithMaxRetryDelay` (30s), `WithUserAgent`, `WithHTTPClient`

## Phát triển

```bash
go vet ./...
go test ./...
```

Kiểm thử thật (chỉ đọc) chỉ chạy khi có `HITECHCLOUD_TOKEN` hoặc `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

## Giấy phép

MIT
