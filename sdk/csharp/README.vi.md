> [English](README.md) | **Tiếng Việt**

# HiTechCloud C# SDK

SDK C# cho HiTechCloud UserAPI - Quản lý hosting, domains, DNS, SSL, thanh toán và nhiều hơn nữa.

## v2: base URL, xác thực, thử lại

Preset: `production` (mặc định, `https://api.hitechcloud.vn/api`), `ote` (`https://ote.hitechcloud.vn/api`), `legacy` (`https://api.hitechcloud.vn/api`). Tiền tố `/api` nằm trong base URL; đường dẫn endpoint không lặp lại nó. `https://my.hitechcloud.vn/api` đã đóng với bên ngoài và chuyển hướng 308 sang `https://api.hitechcloud.vn/api`; nhiều thư viện HTTP bỏ header `Authorization` khi theo chuyển hướng, hãy dùng các preset ở trên. Biến môi trường: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN` (token cá nhân `hbuat_...`, khuyên dùng), `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

```csharp
var client = new HiTechCloudClient();                                // HITECHCLOUD_API_URL + HITECHCLOUD_TOKEN
var legacy = new HiTechCloudClient("hbuat_...", "legacy");
await client.LoginAsync("demo@ote.hitechcloud.vn", "ote-demo-2026"); // JWT + refresh; 2FA code as 3rd argument
var raw = await client.RequestAsync("GET", "/details");
```

JWT được làm mới một lần khi gặp `401` (`POST /token`); bước 2FA gửi mã trong `code`/`mfa` theo phản hồi của máy chủ. `429` được thử lại cho mọi phương thức, `502`/`503`/`504` chỉ cho GET, theo `Retry-After`. User-Agent: `hitechcloud-sdk-csharp/2.3.0`. Tài liệu: <https://developers.hitechcloud.vn/sdk>

## Cài đặt

Gói chưa có trên nuget.org (sẽ bật khi tài khoản được cấu hình). Build từ tag git rồi tham chiếu gói cục bộ:

```bash
git clone --branch v2.3.0 --depth 1 https://github.com/hitechcloudvn/hitechcloud-sdk.git
dotnet pack hitechcloud-sdk/sdk/csharp/HiTechCloud.SDK.csproj -c Release -o ./nupkgs
dotnet add package HiTechCloud.SDK --version 2.3.0 --source ./nupkgs
```

Hoặc tham chiếu thẳng project: `<ProjectReference Include="path/to/hitechcloud-sdk/sdk/csharp/HiTechCloud.SDK.csproj" />`.

## Bắt đầu nhanh

```csharp
using HiTechCloud.SDK;

// Với API token
var client = new HiTechCloudClient("your-api-token");

// Hoặc đăng nhập bằng email/mật khẩu
var authClient = new HiTechCloudClient();
await authClient.LoginAsync("user@example.com", "password");

// Liệt kê dịch vụ
var services = await client.Services.ServicesAsync();

// Lấy chi tiết domain
var domain = await client.Domains.DomainAsync(123);

// Đăng xuất
await client.LogoutAsync();
```

## Cấu hình

```csharp
// URL gốc tùy chỉnh và cài đặt
var client = new HiTechCloudClient(
    "token",                  // API token (null nếu không xác thực)
    "https://custom.api.com", // URL gốc tùy chỉnh
    true,                     // Chế độ sandbox (OTE)
    30,                       // Thời gian chờ (giây)
    3                         // Số lần thử lại tối đa
);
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

## Xử lý lỗi

```csharp
try
{
    await client.Services.ServicesAsync();
}
catch (AuthenticationException e)
{
    Console.WriteLine("Auth error: " + e.Message);
}
catch (NotFoundException e)
{
    Console.WriteLine("Not found: " + e.Message);
}
catch (RateLimitException e)
{
    Console.WriteLine("Rate limited, retry after: " + e.RetryAfter + "s");
}
catch (ValidationException e)
{
    Console.WriteLine("Validation error: " + e.Message);
}
catch (ServerException e)
{
    Console.WriteLine("Server error: " + e.Message);
}
catch (HiTechCloudException e)
{
    Console.WriteLine("API error: " + e.Message);
}
```

## Kiểm thử

Các unit test được viết bằng xUnit và nằm trong `Tests/`.

```
dotnet test
```

## Yêu cầu

- .NET 8.0+
- System.Text.Json 8.0.0+

## Liên kết

- Repository: https://github.com/hitechcloudvn/hitechcloud-sdk
- API endpoint: https://api.hitechcloud.vn/api
- Sandbox (OTE): https://ote.hitechcloud.vn/api

## Endpoint không có trong User API (2.3.0)

Mọi lời gọi khớp spec User API (`openapi.json`, CI kiểm bằng `tools/check_spec_paths.py`). Các hàm có endpoint không tồn tại trong User API vẫn giữ để tương thích nhưng đã deprecated và ném `EndpointNotAvailableException` (lớp con của `HiTechCloudException`) mà không gửi request: Proxmox Backup (`pbs*`), Email MFA v2, Passkey v2, VNeID eKYC, và các lệnh mức VM của Cloud Instance / Cloud Service: dung lượng đĩa, storage, images, thêm/xoá IP, rDNS, hostname, rebuild network. Dùng lệnh mức dịch vụ nếu có (rDNS của Network Services, hostname của Bare Metal). Đã sửa theo spec: đồng bộ tên miền (POST), chuyển tiếp email (`/domain/{id}/emforwarding`), kiểm tra tên miền (`POST /domain/lookup`), thêm DNSSEC (PUT) và xoá (`/dnssec/{key}`), cập nhật IP bare metal (POST), nguồn (`/service/{id}/poweron|poweroff|reboot`), biểu đồ băng thông (`/service/{id}/bandwidth`), IP theo interface (`/vms/{vmid}/ips?iface=`).

## Giấy phép

MIT
