> [English](README.md) | **Tiếng Việt**

# HiTechCloud Java SDK

SDK Java cho HiTechCloud UserAPI - Quản lý hosting, tên miền, DNS, SSL, thanh toán và nhiều hơn nữa.

## v2: base URL, xác thực, thử lại

Preset: `production` (mặc định, `https://api.hitechcloud.vn/api`), `ote` (`https://ote.hitechcloud.vn/api`), `legacy` (`https://api.hitechcloud.vn/api`). Tiền tố `/api` nằm trong base URL; đường dẫn endpoint không lặp lại nó. `https://my.hitechcloud.vn/api` đã đóng với bên ngoài và chuyển hướng 308 sang `https://api.hitechcloud.vn/api`; nhiều thư viện HTTP bỏ header `Authorization` khi theo chuyển hướng, hãy dùng các preset ở trên. Biến môi trường: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN` (token cá nhân `hbuat_...`, khuyên dùng), `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

```java
HiTechCloudClient client = new HiTechCloudClient();                 // HITECHCLOUD_API_URL + HITECHCLOUD_TOKEN
HiTechCloudClient legacy = new HiTechCloudClient("hbuat_...", "legacy", 30, 3);
client.login("demo@ote.hitechcloud.vn", "ote-demo-2026", null);     // JWT + refresh; 2FA code as 3rd argument
Map<String, Object> raw = client.request("GET", "/details", null, null);
```

JWT được làm mới một lần khi gặp `401` (`POST /token`); bước 2FA gửi mã trong `code`/`mfa` theo phản hồi của máy chủ. `429` được thử lại cho mọi phương thức, `502`/`503`/`504` chỉ cho GET, theo `Retry-After`. User-Agent: `hitechcloud-sdk-java/2.3.0`. Tài liệu: <https://developers.hitechcloud.vn/sdk>

## Cài đặt

Gói có trên GitHub Packages (`maven.pkg.github.com/hitechcloudvn/hitechcloud-sdk`, cần token GitHub quyền `read:packages`); Maven Central sẽ bật khi tài khoản được cấu hình. Có thể build từ mã nguồn: `cd sdk/java && mvn -B package`.

### Maven
```xml
<repositories>
    <repository>
        <id>github</id>
        <url>https://maven.pkg.github.com/hitechcloudvn/hitechcloud-sdk</url>
    </repository>
</repositories>

<dependency>
    <groupId>vn.hitechcloud</groupId>
    <artifactId>hitechcloud-sdk</artifactId>
    <version>2.3.0</version>
</dependency>
```
(đặt token cho server id `github` trong `~/.m2/settings.xml`)

### Gradle
```groovy
repositories {
    maven {
        url 'https://maven.pkg.github.com/hitechcloudvn/hitechcloud-sdk'
        credentials { username = System.getenv('GITHUB_ACTOR'); password = System.getenv('GITHUB_TOKEN') }
    }
}
implementation 'vn.hitechcloud:hitechcloud-sdk:2.3.0'
```

## Bắt đầu nhanh

```java
import vn.hitechcloud.sdk.HiTechCloudClient;

// Với API token
HiTechCloudClient client = new HiTechCloudClient("your-api-token");

// Đăng nhập bằng email/mật khẩu
HiTechCloudClient client = new HiTechCloudClient(null);
client.login("user@example.com", "password");

// Liệt kê dịch vụ
var services = client.services().list(null);

// Lấy chi tiết tên miền
var domain = client.domains().get(123);

// Đăng xuất
client.logout();
```

## Cấu hình

```java
// URL gốc tùy chỉnh và cài đặt
HiTechCloudClient client = new HiTechCloudClient(
    "token",                    // API token (null nếu không dùng xác thực)
    HiTechCloudClient.OTE_URL, // URL sandbox
    30,                         // Thời gian chờ (giây)
    3                           // Số lần thử lại tối đa
);
```

## Tài nguyên

### Xác thực
```java
client.auth().login(email, password);
client.auth().logout();
client.auth().refreshToken();
client.auth().revokeToken();
client.auth().passwordReset(email);
client.auth().signup(email, password, firstName, lastName);
```

### Người dùng
```java
client.users().getDetails();
client.users().updateDetails(data);
client.users().getLogs();
```

### Dịch vụ
```java
client.services().list(params);
client.services().get(serviceId);
client.services().listMethods();
client.services().cancel(serviceId, reason);
client.services().getLabel(serviceId);
client.services().setLabel(serviceId, label);
client.services().renew(serviceId);
client.services().listBillingCycles(serviceId);
client.services().changeBillingCycle(serviceId, billingCycle);
```

### Tên miền
```java
client.domains().list(params);
client.domains().get(domainId);
client.domains().getByName(name);
client.domains().whois(domain);
client.domains().checkAvailability(domain);
client.domains().getNameservers(domainId);
client.domains().updateNameservers(domainId, ns);
client.domains().getEppCode(domainId);
client.domains().order(domain, years, extra);
client.domains().renew(domainId, years);
```

### Quản lý DNS
```java
client.dnsManage().getRecords(domainId);
client.dnsManage().createRecord(domainId, data);
client.dnsManage().updateRecord(domainId, recordId, data);
client.dnsManage().deleteRecord(domainId, recordId);
client.dnsManage().getRecordTypes();
client.dnsManage().getDnssecRecords(domainId);
```

### DNS
```java
client.dns().list(params);
client.dns().listForService(serviceId);
client.dns().addZone(data);
client.dns().getZone(zoneId);
client.dns().deleteZone(zoneId);
client.dns().addRecord(zoneId, data);
client.dns().editRecord(zoneId, recordId, data);
client.dns().deleteRecord(zoneId, recordId);
```

### SSL
```java
client.ssl().list(params);
client.ssl().get(sslId);
client.ssl().download(sslId);
client.ssl().listAvailable(params);
client.ssl().order(data);
client.ssl().listServerSoftware();
```

### Thanh toán
```java
client.billing().getBalance();
client.billing().listInvoices(params);
client.billing().getInvoice(invoiceId);
client.billing().applyCredit(amount);
client.billing().getPaymentMethods();
client.billing().getPaymentFees();
```

### Hỗ trợ
```java
client.support().listDepartments();
client.support().listTickets(params);
client.support().getTicket(ticketId);
client.support().createTicket(data);
client.support().replyTicket(ticketId, message);
client.support().closeTicket(ticketId);
client.support().listNews(params);
client.support().listKbCategories();
client.support().listKbArticles(params);
client.support().searchKb(query);
client.support().listAnnouncements(params);
```

### Liên hệ
```java
client.contacts().list(params);
client.contacts().get(contactId);
client.contacts().create(data);
client.contacts().update(contactId, data);
client.contacts().delete(contactId);
```

### Giỏ hàng
```java
client.cart().get();
client.cart().add(data);
client.cart().remove(itemId);
client.cart().applyPromo(code);
client.cart().checkout(data);
client.cart().getPaymentMethods();
```

### Thông báo
```java
client.notifications().list(params);
client.notifications().getPreferences();
client.notifications().updatePreferences(data);
```

### Tiếp thị liên kết
```java
client.affiliate().getDetails();
client.affiliate().getBalance();
client.affiliate().getPayout();
client.affiliate().updatePayout(data);
client.affiliate().listReferrals(params);
client.affiliate().listTransactions(params);
```

### Cloud GPU
```java
client.cloudGpu().list(params);
client.cloudGpu().get(gpuId);
client.cloudGpu().start(gpuId);
client.cloudGpu().stop(gpuId);
client.cloudGpu().restart(gpuId);
client.cloudGpu().getConsole(gpuId);
```

### Virtualizor
```java
client.virtualizor().list(params);
client.virtualizor().get(vpsId);
client.virtualizor().start(vpsId);
client.virtualizor().stop(vpsId);
```

## Xử lý lỗi

```java
try {
    client.services().list(null);
} catch (AuthenticationException e) {
    System.out.println("Auth error: " + e.getMessage());
} catch (NotFoundException e) {
    System.out.println("Not found: " + e.getMessage());
} catch (RateLimitException e) {
    System.out.println("Rate limited, retry after: " + e.getRetryAfter() + "s");
} catch (ValidationException e) {
    System.out.println("Validation error: " + e.getMessage());
} catch (ServerException e) {
    System.out.println("Server error: " + e.getMessage());
} catch (HiTechCloudException e) {
    System.out.println("API error: " + e.getMessage());
}
```

## Yêu cầu

- Java 11+
- Gson 2.10.1+

## Endpoint không có trong User API (2.3.0)

Mọi lời gọi khớp spec User API (`openapi.json`, CI kiểm bằng `tools/check_spec_paths.py`). Các hàm có endpoint không tồn tại trong User API vẫn giữ để tương thích nhưng đã deprecated và ném `EndpointNotAvailableException` (lớp con của `HiTechCloudException`) mà không gửi request: Proxmox Backup (`pbs*`), Email MFA v2, Passkey v2, VNeID eKYC, và các lệnh mức VM của Cloud Instance / Cloud Service: dung lượng đĩa, storage, images, thêm/xoá IP, rDNS, hostname, rebuild network. Dùng lệnh mức dịch vụ nếu có (rDNS của Network Services, hostname của Bare Metal). Đã sửa theo spec: đồng bộ tên miền (POST), chuyển tiếp email (`/domain/{id}/emforwarding`), kiểm tra tên miền (`POST /domain/lookup`), thêm DNSSEC (PUT) và xoá (`/dnssec/{key}`), cập nhật IP bare metal (POST), nguồn (`/service/{id}/poweron|poweroff|reboot`), biểu đồ băng thông (`/service/{id}/bandwidth`), IP theo interface (`/vms/{vmid}/ips?iface=`).

## Giấy phép

MIT
