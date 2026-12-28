> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho TypeScript / JavaScript

SDK TypeScript / JavaScript chính thức cho [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Tài liệu: <https://developers.hitechcloud.vn/sdk>

Viết bằng TypeScript strict, kèm khai báo kiểu, không phụ thuộc runtime (dùng `fetch` có sẵn, Node.js 18+). Lớp resource sinh từ `scripts/endpoints.json` bằng `scripts/generate-resources.py`.

## Cài đặt

```bash
npm install https://github.com/hitechcloudvn/hitechcloud-sdk/releases/download/v2.3.0/hitechcloud-sdk-2.3.0.tgz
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

```ts
import { HiTechCloud, RateLimitError, TwoFactorRequiredError } from "hitechcloud-sdk";

// 1. Personal access token (recommended): reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
const client = new HiTechCloud();

// or explicitly
const legacy = new HiTechCloud({ baseUrl: "legacy", token: process.env.HITECHCLOUD_TOKEN });

const details = await client.users.getDetails();
const { invoices } = await client.billing.listInvoices();
const raw = await client.request("GET", "/balance"); // any endpoint, no /api prefix

for await (const ticket of client.paginate("/tickets", { itemsKey: "tickets", perPage: 50 })) {
  console.log(ticket);
}
```

## Xác thực

```ts
// 2. Email + password (lazy login, refresh once on 401)
const ote = new HiTechCloud({ baseUrl: "ote", username: "demo@ote.hitechcloud.vn", password: "ote-demo-2026" });

// 3. Two-factor: supply a code or a handler
await client.login("you@example.com", "secret", { onTwoFactor: async (challenge) => promptForCode(challenge) });
```

Token cá nhân (`hbuat_...`) không bao giờ được làm mới. JWT từ `/login` được làm mới một lần khi gặp `401` qua `POST /token`, rồi yêu cầu được gửi lại một lần. Bước 2FA được xử lý theo phản hồi của máy chủ (gửi lại mã trong `code`/`mfa`).

## Lỗi và thử lại

```ts
try {
  await client.services.get(123);
} catch (e) {
  if (e instanceof RateLimitError) console.log("retry after", e.retryAfter);
  else if (e instanceof TwoFactorRequiredError) console.log("2FA needed", e.body);
  else throw e; // HiTechCloudError has .status and .body
}
```

`429` được thử lại cho mọi phương thức, `502`/`503`/`504`/lỗi mạng chỉ cho `GET`/`HEAD`, theo `Retry-After` (nếu không có thì backoff mũ kèm jitter), tối đa `maxRetries` lần và không chờ quá mức trần.

Các hàm có endpoint không nằm trong User API (`openapi.json`): toàn bộ `ProxmoxBackup`, `EmailMfaV2`, `PasskeyV2`, `VNeIdeKyc`, và ở `CloudInstance` các hàm dung lượng đĩa, storage, images, thêm/xoá IP, rDNS của VM, rebuild network cùng hostname VM của `CloudService`, bị đánh dấu deprecated từ 2.3.0: không gửi request và báo lỗi `EndpointNotAvailableError` (a `HiTechCloudError`). Các hàm đã chuyển sang đúng path của spec (đồng bộ tên miền, chuyển tiếp email, kiểm tra tên miền, DNSSEC, bật/tắt nguồn, băng thông, sửa IP) xem CHANGELOG.

## Tuỳ chọn

`baseUrl`, `token`, `refreshToken`, `username`, `password`, `twoFactorCode`, `onTwoFactor`, `timeout` (ms, 30000), `maxRetries` (3), `maxRetryDelay` (ms, 30000), `userAgent`, `headers`, `fetch`

## Phát triển

```bash
npm install
npm run lint
npm test
npm run build
```

Kiểm thử thật (chỉ đọc) chỉ chạy khi có `HITECHCLOUD_TOKEN` hoặc `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

## Giấy phép

MIT
