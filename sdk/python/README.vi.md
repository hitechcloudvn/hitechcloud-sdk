> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho Python

SDK Python chính thức cho [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Tài liệu: <https://developers.hitechcloud.vn/sdk>

Có kiểu (`py.typed`), Python 3.10+, chỉ phụ thuộc `requests`.

## Cài đặt

```bash
pip install "hitechcloud-sdk @ git+https://github.com/hitechcloudvn/hitechcloud-sdk@v2.3.0#subdirectory=sdk/python"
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

## Xác thực

```python
# 2. Email + password (lazy login, refresh once on 401)
ote = HiTechCloud(base_url="ote", username="demo@ote.hitechcloud.vn", password="ote-demo-2026")

# 3. Two-factor: supply a code or a handler
client.login("you@example.com", "secret", on_two_factor=lambda challenge: input("Code: "))
```

Token cá nhân (`hbuat_...`) không bao giờ được làm mới. JWT từ `/login` được làm mới một lần khi gặp `401` qua `POST /token`, rồi yêu cầu được gửi lại một lần. Bước 2FA được xử lý theo phản hồi của máy chủ (gửi lại mã trong `code`/`mfa`).

## Lỗi và thử lại

```python
from hitechcloud import HiTechCloudError, RateLimitError, TwoFactorRequiredError

try:
    client.services.get(123)
except RateLimitError as e:
    print("retry after", e.retry_after)
except HiTechCloudError as e:
    print(e.status, e.body)
```

`429` được thử lại cho mọi phương thức, `502`/`503`/`504`/lỗi mạng chỉ cho `GET`/`HEAD`, theo `Retry-After` (nếu không có thì backoff mũ kèm jitter), tối đa `maxRetries` lần và không chờ quá mức trần.

Các hàm có endpoint không nằm trong User API (`openapi.json`): toàn bộ `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2`, `VNeIdeKyc`, và ở `CloudInstance` các hàm dung lượng đĩa, storage, images, thêm/xoá IP, rDNS của VM, rebuild network cùng hostname VM của `CloudService`, bị đánh dấu deprecated từ 2.3.0: không gửi request và báo lỗi `hitechcloud.EndpointNotAvailableError` (a `HiTechCloudError`). Các hàm đã chuyển sang đúng path của spec (đồng bộ tên miền, chuyển tiếp email, kiểm tra tên miền, DNSSEC, bật/tắt nguồn, băng thông, sửa IP) xem CHANGELOG.

## Tuỳ chọn

`base_url`, `token`, `username`, `password`, `refresh_token`, `two_factor_code`, `on_two_factor`, `timeout` (s, 30), `max_retries` (3), `max_retry_delay` (s, 30), `user_agent`

## Phát triển

```bash
pip install -e ".[dev]"
ruff check .
mypy hitechcloud
pytest
```

Kiểm thử thật (chỉ đọc) chỉ chạy khi có `HITECHCLOUD_TOKEN` hoặc `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

## Giấy phép

MIT
