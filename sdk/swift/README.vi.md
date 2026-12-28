> [English](README.md) | **Tiếng Việt**

# HiTechCloud SDK cho Swift

SDK Swift chính thức cho User API HiTechCloud: 345 phương thức trong 38 nhóm, cùng tên với các ngôn ngữ khác. async/await trên `URLSession`, không phụ thuộc gói ngoài. iOS 15+, macOS 12+, tvOS 15+, watchOS 8+ và Linux (Swift 5.9+).

## Cài đặt (Swift Package Manager)

`Package.swift` nằm ở gốc repo `hitechcloud-sdk` (mã ở `sdk/swift/`), nên khai báo thẳng theo tag git:

```swift
.package(url: "https://github.com/hitechcloudvn/hitechcloud-sdk.git", from: "2.3.0")
// target: .product(name: "HiTechCloudSDK", package: "hitechcloud-sdk")
```

## Bắt đầu nhanh

```swift
import HiTechCloudSDK

let api = try HiTechCloud(HiTechCloudOptions(token: "hbuat_..."))
print(try await api.users.getDetails())
for try await ticket in api.paginate("/tickets", itemsKey: "tickets", perPage: 50) { print(ticket) }
```

Môi trường thử nghiệm: `baseURL: "ote"` hoặc `HITECHCLOUD_API_URL=ote`.

## Xác thực, lỗi, thử lại

1. Token cá nhân `hbuat_...` (khuyên dùng), không bao giờ làm mới.
2. Email và mật khẩu: đăng nhập lười; xác thực hai lớp qua `twoFactorCode` hoặc `onTwoFactor`, thiếu thì lỗi kind `.twoFactorRequired`.
3. JWT kèm `refreshToken`: gặp 401 thì làm mới một lần rồi gọi lại một lần.

Mọi lỗi là `HiTechCloudError` với `kind`, `status`, `code`, `message`, `retryAfter`. Quy tắc thử lại giống các SDK khác (429 mọi phương thức; 502/503/504 và lỗi mạng chỉ GET/HEAD; tối đa 3 lần; `Retry-After` tối đa 30 giây). Nên lưu token trong Keychain.

Từ 2.3.0 các hàm có endpoint không nằm trong User API (`proxmoxBackup`, `passkeyV2`, `emailMfaV2`, `vneidekyc`, và `cloudInstance` storage/images/rDNS/thêm-xoá IP/rebuildNetwork, `cloudService.setHostname`) bị đánh dấu deprecated và ném lỗi kind `.endpointNotAvailable`, không gửi request.

Mã sinh tự động từ `sdk/nodejs/scripts/endpoints.json`; không sửa tay.
