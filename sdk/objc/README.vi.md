> [English](README.md) | **Tiếng Việt**

# HiTechCloud hitechcloud-sdk — Objective-C SDK

> **Trạng thái:** v1 (cộng đồng duy trì, chưa kiểm thử trong CI). Phiên bản 2.3.0. Dùng cho production nên chọn
> SDK v2 (Go, Python, Node.js, PHP, Java, C#, Ruby, Rust, Kotlin, Swift, Dart) trong [README chính](../../README.vi.md).

### Tham số đường dẫn, môi trường, endpoint không có (2.3.0)

Đường dẫn có placeholder như `{id}`, `{vmid}`. Truyền chúng thành tham số có tên của lời gọi; SDK điền vào
đường dẫn (thiếu thì báo lỗi phía client, không gửi request), các tham số còn lại thành query string
(GET/DELETE) hoặc thân JSON (POST/PUT). Base URL: `https://api.hitechcloud.vn` (production) và
`https://ote.hitechcloud.vn` (môi trường thử OTE).

```objectivec
HCClient *client = [[HCClient alloc] initWithBaseUrl:HCBaseURLProduction token:@"your-token" timeout:30 maxRetries:3]; // or HCBaseURLOTE
[client.services get:@{@"id": @123} completion:^(NSDictionary *result, NSError *error) { /* ... */ }];
```

Lệnh nguồn nhận `poweron`, `poweroff`, `reboot` (bí danh on/start, off/stop/shutdown, restart/reset).
Các phương thức có endpoint không thuộc HiTechCloud User API (`proxmoxBackup`, `emailMfaV2`, `passkeyV2`,
`vneidekyc`, và các lời gọi disk-usage, storage, images, thêm/xoá IP, rDNS VM, rebuild-network, hostname VM)
báo lỗi "not available in the HiTechCloud User API" và không gửi request.

## Cài đặt

```ruby
pod 'HiTechCloudSDK'
```

## Tài nguyên

| Tài nguyên | Mô tả | Phương thức |
|----------|-------------|---------|
| `Affiliate` | Affiliate: quản lý chương trình affiliate | 6 |
| `AffiliatesAdvanced` | AffiliatesAdvanced: quản lý affiliate nâng cao với client_id | 14 |
| `AiFactory` | HiTechCloud AI Factory: templates, instances, khóa SSH, volumes, clusters | 36 |
| `Auth` | Xác thực tài khoản: đăng nhập, đăng xuất, làm mới token, đăng ký, đặt lại mật khẩu | 6 |
| `BareMetal` | Bare Metal & Colocation: cài đặt lại, chẩn đoán, rescue, thông tin server, IPs, VLANs, nguồn | 21 |
| `Billing` | Thanh toán & Hợp đồng: số dư, hóa đơn, phương thức thanh toán | 6 |
| `Cart` | Cart: quản lý giỏ hàng | 6 |
| `CephS3` | Ceph S3: kết nối S3, credentials, lưu lượng sử dụng, buckets, sub-users, xoay khóa | 11 |
| `CloudGpu` | Cloud GPU: quản lý GPU instance | 6 |
| `CloudInstance` | Cloud Instance: quản lý toàn bộ vòng đời VM | 25 |
| `CloudService` | Cloud Service: tắt VM, reset, hostname, IP pools, networks, interfaces | 10 |
| `CloudVm` | Cloud Virtual Machine: nâng cấp, tài nguyên, templates, ISO, boot, PXE | 9 |
| `Collocation` | Dịch vụ Collocation: quản lý cổng PDU | 3 |
| `Contacts` | Contacts: quản lý liên hệ của tài khoản | 5 |
| `Dns` | DNS: quản lý zones và records cho các dịch vụ | 8 |
| `DnsManage` | DNS Manage: DNS records của domain, DNSSEC, đăng ký nameserver | 10 |
| `Domains` | Domains: WHOIS, nameservers, EPP, đăng ký, liên hệ, chuyển tiếp email | 22 |
| `EmailMfaV2` | EmailMfaV2: quản lý MFA dựa trên email | 6 |
| `Hosting` | Dịch vụ Hosting: cài đặt lại, trạng thái, băng thông, reset | 6 |
| `Ipam` | HiTechCloudIPAM: địa chỉ IP, subnets, reverse DNS | 4 |
| `LocationV2` | LocationV2: tra cứu quốc gia, bang/tỉnh, thành phố | 4 |
| `NetworkServices` | Dịch vụ Network: địa chỉ IP và reverse DNS cho các dịch vụ | 3 |
| `Notifications` | Notifications: quản lý tùy chọn thông báo | 3 |
| `Partner` | Partner: chương trình đối tác, tiers, giá, khách hàng, thu nhập, ví, payouts, leads, referral, tỷ giá | 13 |
| `PasskeyV2` | PasskeyV2: quản lý MFA dựa trên passkey | 6 |
| `Pmg` | HiTechCloudPMG: cấu hình và quản lý lọc email | 4 |
| `Proxmox` | HiTechCloudProxmox: trạng thái máy, nguồn, VMs, IPs, backups, snapshots, băng thông | 10 |
| `ProxmoxBackup` | Proxmox Backup: kết nối PBS, credentials, lưu lượng sử dụng, snapshots, groups, mật khẩu, token | 9 |
| `ServiceStatus` | Service Status: liệt kê và quản lý trạng thái dịch vụ | 2 |
| `Services` | Services: danh sách, chi tiết, hủy, gia hạn, chu kỳ thanh toán | 9 |
| `Ssl` | Chứng chỉ SSL: liệt kê, đặt mua, tải chứng chỉ | 6 |
| `Support` | Support: tickets, phòng ban, tin tức, knowledgebase | 13 |
| `UrlShortener` | URL Shortener: rút gọn URL, quản lý links, thống kê | 6 |
| `Users` | Hồ sơ người dùng: xem/cập nhật thông tin tài khoản, logs | 3 |
| `Vcloudstack` | vCloudStack Public Cloud: rescue, unrescue, console, lưu lượng sử dụng | 4 |
| `Virtualizor` | Virtualizor: quản lý VPS qua bảng điều khiển Virtualizor | 4 |
| `Vneidekyc` | VNeIDEKYC: xác minh danh tính eKYC và xác minh tổ chức | 16 |
| `WillExpired` | WillExpired: quản lý dịch vụ và domain sắp hết hạn | 10 |

## Giấy phép

MIT
