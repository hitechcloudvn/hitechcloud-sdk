> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho Dart và Flutter

SDK Dart chính thức cho User API HiTechCloud: 345 phương thức trong 38 nhóm, cùng tên với các ngôn ngữ khác. Dart thuần trên `package:http`, null safety, chạy với Flutter trên Android, iOS, web và desktop.

## Cài đặt

Từ pub.dev (khi đã đăng): `hitechcloud_sdk: ^2.3.0`. Dùng ngay từ git:

```yaml
dependencies:
  hitechcloud_sdk:
    git:
      url: https://github.com/hitechcloudvn/hitechcloud-sdk.git
      path: sdk/dart
      ref: v2.3.0
```

## Bắt đầu nhanh

```dart
final api = HiTechCloud(token: 'hbuat_...');
print(await api.users.getDetails());
await for (final ticket in api.paginate('/tickets', 'tickets', perPage: 50)) {
  print(ticket);
}
api.close();
```

Môi trường thử nghiệm: `baseUrl: 'ote'` hoặc `HITECHCLOUD_API_URL=ote` (biến môi trường không đọc được trên web).

## Xác thực, lỗi, thử lại

1. Token cá nhân `hbuat_...` (khuyên dùng), không bao giờ làm mới.
2. Email và mật khẩu: đăng nhập lười; xác thực hai lớp qua `twoFactorCode` hoặc `onTwoFactor`, thiếu thì ném `TwoFactorRequiredException`.
3. JWT kèm `refreshToken`: gặp 401 thì làm mới một lần rồi gọi lại một lần.

Lỗi có kiểu giống bản Kotlin (`AuthenticationException`, `RateLimitException` có `retryAfter`, ...). Quy tắc thử lại giống các SDK khác. Trong Flutter nên lưu token bằng secure storage.

Từ 2.3.0 các hàm có endpoint không nằm trong User API (`proxmoxBackup`, `passkeyV2`, `emailMfaV2`, `vneidekyc`, và `cloudInstance` storage/images/rDNS/thêm-xoá IP/rebuildNetwork, `cloudService.setHostname`) bị đánh dấu deprecated và ném `EndpointNotAvailableException`, không gửi request.

Mã sinh tự động từ `sdk/nodejs/scripts/endpoints.json`; không sửa tay.
