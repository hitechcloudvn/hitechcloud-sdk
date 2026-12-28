> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud Java SDK

Java SDK for HiTechCloud UserAPI - Manage hosting, domains, DNS, SSL, billing, and more.

## v2: base URL, authentication, retries

Presets: `production` (default, `https://api.hitechcloud.vn/api`), `ote` (`https://ote.hitechcloud.vn/api`), `legacy` (`https://api.hitechcloud.vn/api`). The `/api` prefix is part of the base URL; endpoint paths never repeat it. `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`; HTTP clients often drop `Authorization` on redirects, so use the presets above. Environment variables: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN` (personal access token `hbuat_...`, recommended), `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

```java
HiTechCloudClient client = new HiTechCloudClient();                 // HITECHCLOUD_API_URL + HITECHCLOUD_TOKEN
HiTechCloudClient legacy = new HiTechCloudClient("hbuat_...", "legacy", 30, 3);
client.login("demo@ote.hitechcloud.vn", "ote-demo-2026", null);     // JWT + refresh; 2FA code as 3rd argument
Map<String, Object> raw = client.request("GET", "/details", null, null);
```

JWTs are refreshed once on `401` (`POST /token`); a second factor is sent in `code`/`mfa` when the server asks for it. `429` is retried for every method, `502`/`503`/`504` only for GET, honouring `Retry-After`. User-Agent: `hitechcloud-sdk-java/2.3.0`. Docs: <https://developers.hitechcloud.vn/sdk>

## Installation

Packages are on GitHub Packages (`maven.pkg.github.com/hitechcloudvn/hitechcloud-sdk`, needs a GitHub token with `read:packages`); Maven Central publishing switches on once that account is configured. You can also build from source: `cd sdk/java && mvn -B package`.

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
(put the token for server id `github` in `~/.m2/settings.xml`)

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

## Quick Start

```java
import vn.hitechcloud.sdk.HiTechCloudClient;

// With API token
HiTechCloudClient client = new HiTechCloudClient("your-api-token");

// Login with email/password
HiTechCloudClient client = new HiTechCloudClient(null);
client.login("user@example.com", "password");

// List services
var services = client.services().list(null);

// Get domain details
var domain = client.domains().get(123);

// Logout
client.logout();
```

## Configuration

```java
// Custom base URL and settings
HiTechCloudClient client = new HiTechCloudClient(
    "token",                    // API token (null for no auth)
    HiTechCloudClient.OTE_URL, // Sandbox URL
    30,                         // Timeout (seconds)
    3                           // Max retries
);
```

## Resources

### Auth
```java
client.auth().login(email, password);
client.auth().logout();
client.auth().refreshToken();
client.auth().revokeToken();
client.auth().passwordReset(email);
client.auth().signup(email, password, firstName, lastName);
```

### Users
```java
client.users().getDetails();
client.users().updateDetails(data);
client.users().getLogs();
```

### Services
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

### Domains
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

### DNS Manage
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

### Billing
```java
client.billing().getBalance();
client.billing().listInvoices(params);
client.billing().getInvoice(invoiceId);
client.billing().applyCredit(amount);
client.billing().getPaymentMethods();
client.billing().getPaymentFees();
```

### Support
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

### Contacts
```java
client.contacts().list(params);
client.contacts().get(contactId);
client.contacts().create(data);
client.contacts().update(contactId, data);
client.contacts().delete(contactId);
```

### Cart
```java
client.cart().get();
client.cart().add(data);
client.cart().remove(itemId);
client.cart().applyPromo(code);
client.cart().checkout(data);
client.cart().getPaymentMethods();
```

### Notifications
```java
client.notifications().list(params);
client.notifications().getPreferences();
client.notifications().updatePreferences(data);
```

### Affiliate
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

## Error Handling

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

## Requirements

- Java 11+
- Gson 2.10.1+

## Endpoints not in the User API (2.3.0)

Every call matches the User API spec (`openapi.json`, checked in CI by `tools/check_spec_paths.py`). Methods whose endpoint does not exist in the User API are kept for compatibility but are deprecated and throw `EndpointNotAvailableException` (a subclass of `HiTechCloudException`) without sending a request: Proxmox Backup (`pbs*`), Email MFA v2, Passkey v2, VNeID eKYC, and the VM-level disk usage, storage, images, add/delete IP, rDNS, hostname and rebuild-network calls of Cloud Instance / Cloud Service. Use the service-level calls instead where they exist (Network Services rDNS, Bare Metal hostname). Remapped to the spec: domain sync (POST), email forwarding (`/domain/{id}/emforwarding`), availability (`POST /domain/lookup`), DNSSEC add (PUT) and delete (`/dnssec/{key}`), bare-metal IP update (POST), power (`/service/{id}/poweron|poweroff|reboot`), bandwidth graphs (`/service/{id}/bandwidth`), interface IPs (`/vms/{vmid}/ips?iface=`).

## License

MIT
