> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud hitechcloud-sdk — Objective-C SDK

> **Status:** v1 (community-maintained, untested in CI). Version 2.3.0. For production use the v2 SDKs
> (Go, Python, Node.js, PHP, Java, C#, Ruby, Rust, Kotlin, Swift, Dart) listed in the [main README](../../README.md).

### Path parameters, environments, unavailable endpoints (2.3.0)

Paths contain placeholders such as `{id}` or `{vmid}`. Pass them as named parameters of the call; they are
filled into the path (missing ones fail on the client side without a request), and the remaining parameters
become the query string (GET/DELETE) or the JSON body (POST/PUT). Base URLs: `https://api.hitechcloud.vn`
(production) and `https://ote.hitechcloud.vn` (OTE test environment).

```objectivec
HCClient *client = [[HCClient alloc] initWithBaseUrl:HCBaseURLProduction token:@"your-token" timeout:30 maxRetries:3]; // or HCBaseURLOTE
[client.services get:@{@"id": @123} completion:^(NSDictionary *result, NSError *error) { /* ... */ }];
```

Power actions accept `poweron`, `poweroff`, `reboot` (aliases on/start, off/stop/shutdown, restart/reset).
Methods whose endpoint is not part of the HiTechCloud User API (`proxmoxBackup`, `emailMfaV2`, `passkeyV2`,
`vneidekyc`, and the VM disk-usage, storage, images, add/delete-IP, VM rDNS, rebuild-network and VM hostname
calls) fail with a "not available in the HiTechCloud User API" error and send no request.

## Installation

```ruby
pod 'HiTechCloudSDK'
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

## License

MIT
