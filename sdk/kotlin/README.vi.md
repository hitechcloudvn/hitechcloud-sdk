> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho Kotlin

SDK Kotlin chính thức (JVM 8+ và Android) cho User API HiTechCloud: 345 phương thức trong 38 nhóm, cùng tên với các ngôn ngữ khác của `hitechcloud-sdk`. Dùng coroutines (`suspend`), kết quả `JsonObject` của kotlinx.serialization, truyền tải bằng OkHttp.

## Cài đặt

GitHub Packages (cần token có quyền `read:packages`), khai báo kho `https://maven.pkg.github.com/hitechcloudvn/hitechcloud-sdk` rồi:

```kotlin
dependencies {
    implementation("vn.hitechcloud:hitechcloud-sdk-kotlin:2.3.0")
}
```

Khi gói có trên Maven Central thì chỉ cần `mavenCentral()`. Android cần quyền `android.permission.INTERNET`.

## Bắt đầu nhanh

```kotlin
val api = HiTechCloud(HiTechCloudOptions(token = "hbuat_..."))
println(api.users.getDetails())
api.paginate("/tickets", "tickets", perPage = 50).collect { println(it) }
```

Môi trường thử nghiệm: `baseUrl = "ote"` hoặc biến `HITECHCLOUD_API_URL=ote`.

## Xác thực, lỗi, thử lại

1. Token cá nhân `hbuat_...` (khuyên dùng): `token` hoặc `HITECHCLOUD_TOKEN`, không bao giờ làm mới.
2. Email và mật khẩu: đăng nhập lười ở lần gọi đầu; xác thực hai lớp qua `twoFactorCode` hoặc `onTwoFactor`, thiếu thì ném `TwoFactorRequiredException`.
3. JWT kèm `refreshToken`: gặp 401 thì làm mới một lần qua `POST /token` rồi gọi lại một lần.

Lỗi có kiểu: 401 `AuthenticationException`, 403 `AuthorizationException`, 404 `NotFoundException`, 400/422 `ValidationException`, 429 `RateLimitException` (`retryAfter`), 5xx `ServerException`, mất kết nối `NetworkException`/`RequestTimeoutException`. 429 được thử lại với mọi phương thức; 502/503/504 và lỗi mạng chỉ thử lại với GET/HEAD; tối đa 3 lần, tôn trọng `Retry-After` (mỗi lần chờ tối đa 30 giây).

Mã sinh tự động từ `sdk/nodejs/scripts/endpoints.json`; không sửa tay.

## Endpoint không có trong User API (2.3.0)

Mọi lời gọi khớp spec User API (`openapi.json`, CI kiểm bằng `tools/check_spec_paths.py`). Các hàm có endpoint không tồn tại trong User API vẫn giữ để tương thích nhưng đã deprecated và ném `EndpointNotAvailableException` (lớp con của `HiTechCloudException`) mà không gửi request: Proxmox Backup (`pbs*`), Email MFA v2, Passkey v2, VNeID eKYC, và các lệnh mức VM của Cloud Instance / Cloud Service: dung lượng đĩa, storage, images, thêm/xoá IP, rDNS, hostname, rebuild network. Dùng lệnh mức dịch vụ nếu có (rDNS của Network Services, hostname của Bare Metal). Đã sửa theo spec: đồng bộ tên miền (POST), chuyển tiếp email (`/domain/{id}/emforwarding`), kiểm tra tên miền (`POST /domain/lookup`), thêm DNSSEC (PUT) và xoá (`/dnssec/{key}`), cập nhật IP bare metal (POST), nguồn (`/service/{id}/poweron|poweroff|reboot`), biểu đồ băng thông (`/service/{id}/bandwidth`), IP theo interface (`/vms/{vmid}/ips?iface=`).
