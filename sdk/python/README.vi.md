> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho Python

SDK Python chính thức cho [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Tài liệu: <https://developers.hitechcloud.vn/sdk>

Có kiểu (`py.typed`), Python 3.10+, chỉ phụ thuộc `requests`.

## Cài đặt

```bash
pip install hitechcloud-sdk
```

## Base URL

| Preset | URL |
|--------|-----|
| `production` (mặc định) | `https://api.hitechcloud.vn` |
| `ote` | `https://ote.hitechcloud.vn` (sandbox, tài khoản demo `demo@ote.hitechcloud.vn` / `ote-demo-2026`) |
| `legacy` / `my` | `https://my.hitechcloud.vn/api` |

Đường dẫn không có tiền tố `/api`. **Tới khi `api.hitechcloud.vn` mở, đặt `HITECHCLOUD_API_URL=https://my.hitechcloud.vn/api`.**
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
