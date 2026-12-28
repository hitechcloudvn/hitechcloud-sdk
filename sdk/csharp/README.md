> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud C# SDK

C# SDK for HiTechCloud UserAPI - Manage hosting, domains, DNS, SSL, billing, and more.

## v2: base URL, authentication, retries

Presets: `production` (default, `https://api.hitechcloud.vn/api`), `ote` (`https://ote.hitechcloud.vn/api`), `legacy` (`https://api.hitechcloud.vn/api`). The `/api` prefix is part of the base URL; endpoint paths never repeat it. `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`; HTTP clients often drop `Authorization` on redirects, so use the presets above. Environment variables: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN` (personal access token `hbuat_...`, recommended), `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

```csharp
var client = new HiTechCloudClient();                                // HITECHCLOUD_API_URL + HITECHCLOUD_TOKEN
var legacy = new HiTechCloudClient("hbuat_...", "legacy");
await client.LoginAsync("demo@ote.hitechcloud.vn", "ote-demo-2026"); // JWT + refresh; 2FA code as 3rd argument
var raw = await client.RequestAsync("GET", "/details");
```

JWTs are refreshed once on `401` (`POST /token`); a second factor is sent in `code`/`mfa` when the server asks for it. `429` is retried for every method, `502`/`503`/`504` only for GET, honouring `Retry-After`. User-Agent: `hitechcloud-sdk-csharp/2.3.0`. Docs: <https://developers.hitechcloud.vn/sdk>

## Installation

The package is not on nuget.org yet (publishing switches on once that account is configured). Build it from the git tag and reference the local package:

```bash
git clone --branch v2.3.0 --depth 1 https://github.com/hitechcloudvn/hitechcloud-sdk.git
dotnet pack hitechcloud-sdk/sdk/csharp/HiTechCloud.SDK.csproj -c Release -o ./nupkgs
dotnet add package HiTechCloud.SDK --version 2.3.0 --source ./nupkgs
```

Or reference the project directly: `<ProjectReference Include="path/to/hitechcloud-sdk/sdk/csharp/HiTechCloud.SDK.csproj" />`.

## Quick Start

```csharp
using HiTechCloud.SDK;

// With API token
var client = new HiTechCloudClient("your-api-token");

// Or login with email/password
var authClient = new HiTechCloudClient();
await authClient.LoginAsync("user@example.com", "password");

// List services
var services = await client.Services.ServicesAsync();

// Get domain details
var domain = await client.Domains.DomainAsync(123);

// Logout
await client.LogoutAsync();
```

## Configuration

```csharp
// Custom base URL and settings
var client = new HiTechCloudClient(
    "token",                  // API token (null for no auth)
    "https://custom.api.com", // Custom base URL
    true,                     // Sandbox (OTE) mode
    30,                       // Timeout (seconds)
    3                         // Max retries
);
```

## Resources

| Resource | Description | Methods |
|----------|-------------|---------|
| `Affiliate` | Affiliate: affiliate program management | 6 |
| `AffiliatesAdvanced` | AffiliatesAdvanced: advanced affiliate management with client_id | 14 |
| `AiFactory` | HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters | 36 |
| `Auth` | Account Authentication: login, logout, token refresh, signup, password reset | 6 |
| `BareMetal` | Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power | 21 |
| `Billing` | Billing & Contracts: balance, invoices, payment methods | 6 |
| `Cart` | Cart: shopping cart management | 6 |
| `CephS3` | Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation | 11 |
| `CloudGpu` | Cloud GPU: GPU instance management | 6 |
| `CloudInstance` | Cloud Instance: full VM lifecycle management | 25 |
| `CloudService` | Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces | 10 |
| `CloudVm` | Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE | 9 |
| `Collocation` | Collocation Services: PDU port management | 3 |
| `Contacts` | Contacts: manage account contacts | 5 |
| `Dns` | DNS: zones and records management for services | 8 |
| `DnsManage` | DNS Manage: domain DNS records, DNSSEC, nameserver registration | 10 |
| `Domains` | Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding | 22 |
| `EmailMfaV2` | EmailMfaV2: email-based MFA management | 6 |
| `Hosting` | Hosting Services: reinstall, status, bandwidth, reset | 6 |
| `Ipam` | HiTechCloudIPAM: IP addresses, subnets, reverse DNS | 4 |
| `LocationV2` | LocationV2: countries, states, cities lookup | 4 |
| `NetworkServices` | Network Services: IP addresses and reverse DNS for services | 3 |
| `Notifications` | Notifications: manage notification preferences | 3 |
| `Partner` | Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates | 13 |
| `PasskeyV2` | PasskeyV2: passkey-based MFA management | 6 |
| `Pmg` | HiTechCloudPMG: mail filtering configuration and management | 4 |
| `Proxmox` | HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth | 10 |
| `ProxmoxBackup` | Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token | 9 |
| `ServiceStatus` | Service Status: list and manage service statuses | 2 |
| `Services` | Services: list, details, cancel, renew, billing cycle | 9 |
| `Ssl` | SSL Certificates: list, order, download certificates | 6 |
| `Support` | Support: tickets, departments, news, knowledgebase | 13 |
| `UrlShortener` | URL Shortener: shorten URLs, manage links, stats | 6 |
| `Users` | User Profile: view/update account details, logs | 3 |
| `Vcloudstack` | vCloudStack Public Cloud: rescue, unrescue, console, usage | 4 |
| `Virtualizor` | Virtualizor: VPS management via Virtualizor panel | 4 |
| `Vneidekyc` | VNeIDEKYC: eKYC identity verification and organization verification | 16 |
| `WillExpired` | WillExpired: expiring services and domains management | 10 |

## Error Handling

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

## Testing

Unit tests are written with xUnit and live in `Tests/`.

```
dotnet test
```

## Requirements

- .NET 8.0+
- System.Text.Json 8.0.0+

## Links

- Repository: https://github.com/hitechcloudvn/hitechcloud-sdk
- API endpoint: https://api.hitechcloud.vn/api
- Sandbox (OTE): https://ote.hitechcloud.vn/api

## Endpoints not in the User API (2.3.0)

Every call matches the User API spec (`openapi.json`, checked in CI by `tools/check_spec_paths.py`). Methods whose endpoint does not exist in the User API are kept for compatibility but are deprecated and throw `EndpointNotAvailableException` (a subclass of `HiTechCloudException`) without sending a request: Proxmox Backup (`pbs*`), Email MFA v2, Passkey v2, VNeID eKYC, and the VM-level disk usage, storage, images, add/delete IP, rDNS, hostname and rebuild-network calls of Cloud Instance / Cloud Service. Use the service-level calls instead where they exist (Network Services rDNS, Bare Metal hostname). Remapped to the spec: domain sync (POST), email forwarding (`/domain/{id}/emforwarding`), availability (`POST /domain/lookup`), DNSSEC add (PUT) and delete (`/dnssec/{key}`), bare-metal IP update (POST), power (`/service/{id}/poweron|poweroff|reboot`), bandwidth graphs (`/service/{id}/bandwidth`), interface IPs (`/vms/{vmid}/ips?iface=`).

## License

MIT
