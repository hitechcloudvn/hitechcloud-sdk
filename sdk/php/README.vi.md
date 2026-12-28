> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho PHP

SDK PHP chính thức cho [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Tài liệu: <https://developers.hitechcloud.vn/sdk>

PHP 8.1+, Guzzle 7.

## Cài đặt

```bash
composer require hitechcloud/sdk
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

```php
use HiTechCloud\SDK\HiTechCloud;

// 1. Personal access token (recommended): reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
$client = new HiTechCloud();

// or explicitly: base URL / preset, username, password, token
$legacy = new HiTechCloud('legacy', null, null, 'hbuat_...');

$details = $client->users->getDetails();
$invoices = $client->billing->listInvoices()['invoices'];
$raw = $client->request('GET', '/balance'); // any endpoint, no /api prefix

foreach ($client->paginate('/tickets', 'tickets', ['perpage' => 50]) as $ticket) {
    echo $ticket['subject'], PHP_EOL;
}
```

## Xác thực

```php
// 2. Email + password (lazy login, refresh once on 401)
$ote = new HiTechCloud('ote', 'demo@ote.hitechcloud.vn', 'ote-demo-2026');

// 3. Two-factor: supply a code or a handler
$client->login('you@example.com', 'secret', null, fn (array $challenge): string => readline('Code: '));
```

Token cá nhân (`hbuat_...`) không bao giờ được làm mới. JWT từ `/login` được làm mới một lần khi gặp `401` qua `POST /token`, rồi yêu cầu được gửi lại một lần. Bước 2FA được xử lý theo phản hồi của máy chủ (gửi lại mã trong `code`/`mfa`).

## Lỗi và thử lại

```php
use HiTechCloud\SDK\HiTechCloudException;
use HiTechCloud\SDK\RateLimitException;

try {
    $client->services->get(123);
} catch (RateLimitException $e) {
    echo 'retry after ', $e->getRetryAfter();
} catch (HiTechCloudException $e) {
    echo $e->getStatusCode(), ' ', json_encode($e->getBody());
}
```

`429` được thử lại cho mọi phương thức, `502`/`503`/`504`/lỗi mạng chỉ cho `GET`/`HEAD`, theo `Retry-After` (nếu không có thì backoff mũ kèm jitter), tối đa `maxRetries` lần và không chờ quá mức trần.

## Tuỳ chọn

constructor `($baseUrl, $username, $password, $token, $timeout = 30, $maxRetries = 3, $options)`; `$options`: `refreshToken`, `twoFactorCode`, `onTwoFactor`, `maxRetryDelay`, `userAgent`, `handler` (Guzzle)

## Phát triển

```bash
composer install
vendor/bin/phpunit
```

Kiểm thử thật (chỉ đọc) chỉ chạy khi có `HITECHCLOUD_TOKEN` hoặc `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

## Endpoint không có trong User API (2.3.0)

Mọi lời gọi khớp spec User API (`openapi.json`, CI kiểm bằng `tools/check_spec_paths.py`). Các hàm có endpoint không tồn tại trong User API vẫn giữ để tương thích nhưng đã deprecated và ném `HiTechCloud\SDK\EndpointNotAvailableException` (lớp con của `HiTechCloudException`) mà không gửi request: Proxmox Backup (`pbs*`), Email MFA v2, Passkey v2, VNeID eKYC, và các lệnh mức VM của Cloud Instance / Cloud Service: dung lượng đĩa, storage, images, thêm/xoá IP, rDNS, hostname, rebuild network. Dùng lệnh mức dịch vụ nếu có (rDNS của Network Services, hostname của Bare Metal). Đã sửa theo spec: đồng bộ tên miền (POST), chuyển tiếp email (`/domain/{id}/emforwarding`), kiểm tra tên miền (`POST /domain/lookup`), thêm DNSSEC (PUT) và xoá (`/dnssec/{key}`), cập nhật IP bare metal (POST), nguồn (`/service/{id}/poweron|poweroff|reboot`), biểu đồ băng thông (`/service/{id}/bandwidth`), IP theo interface (`/vms/{vmid}/ips?iface=`).

## Giấy phép

MIT
