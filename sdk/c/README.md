> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud hitechcloud-sdk — C SDK

> **Status:** v1 (community-maintained, untested in CI). Version 2.3.0. For production use the v2 SDKs
> (Go, Python, Node.js, PHP, Java, C#, Ruby, Rust, Kotlin, Swift, Dart) listed in the [main README](../../README.md).

### Path parameters, environments, unavailable endpoints (2.3.0)

Paths contain placeholders such as `{id}` or `{vmid}`. Pass them as named parameters of the call; they are
filled into the path (missing ones fail on the client side without a request), and the remaining parameters
become the query string (GET/DELETE) or the JSON body (POST/PUT). Base URLs: `https://api.hitechcloud.vn`
(production) and `https://ote.hitechcloud.vn` (OTE test environment).

```c
hc_client_t *c = hc_client_new(HC_BASE_URL_PRODUCTION, token, 30, 3); /* or HC_BASE_URL_OTE */
/* params = query string with the path placeholders, body = JSON (POST/PUT) or NULL */
char *svc = hc_services_get(c->http, "id=123", NULL);
char *r = hc_bare_metal_power_action(c->http, "id=123&action=reboot", NULL);
if (!r) fprintf(stderr, "%s\n", hc_http_last_error(c->http)); /* client-side error, no request sent */
free(svc); free(r);
```

Power actions accept `poweron`, `poweroff`, `reboot` (aliases on/start, off/stop/shutdown, restart/reset).
Methods whose endpoint is not part of the HiTechCloud User API (`proxmoxBackup`, `emailMfaV2`, `passkeyV2`,
`vneidekyc`, and the VM disk-usage, storage, images, add/delete-IP, VM rDNS, rebuild-network and VM hostname
calls) fail with a "not available in the HiTechCloud User API" error and send no request.

## Requirements

- libcurl, CMake 3.10+

## Installation

```bash
mkdir build && cd build && cmake .. && make && sudo make install
```

## Resources

| Resource | Description | Methods |
|----------|-------------|---------|
| `affiliate` | Affiliate: affiliate program management | 6 |
| `affiliatesAdvanced` | AffiliatesAdvanced: advanced affiliate management with client_id | 14 |
| `aiFactory` | HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters | 36 |
| `auth` | Account Authentication: login, logout, token refresh, signup, password reset | 6 |
| `bareMetal` | Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power | 21 |
| `billing` | Billing & Contracts: balance, invoices, payment methods | 6 |
| `cart` | Cart: shopping cart management | 6 |
| `cephS3` | Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation | 11 |
| `cloudGpu` | Cloud GPU: GPU instance management | 6 |
| `cloudInstance` | Cloud Instance: full VM lifecycle management | 25 |
| `cloudService` | Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces | 10 |
| `cloudVm` | Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE | 9 |
| `collocation` | Collocation Services: PDU port management | 3 |
| `contacts` | Contacts: manage account contacts | 5 |
| `dns` | DNS: zones and records management for services | 8 |
| `dnsManage` | DNS Manage: domain DNS records, DNSSEC, nameserver registration | 10 |
| `domains` | Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding | 22 |
| `emailMfaV2` | EmailMfaV2: email-based MFA management | 6 |
| `hosting` | Hosting Services: reinstall, status, bandwidth, reset | 6 |
| `ipam` | HiTechCloudIPAM: IP addresses, subnets, reverse DNS | 4 |
| `locationV2` | LocationV2: countries, states, cities lookup | 4 |
| `networkServices` | Network Services: IP addresses and reverse DNS for services | 3 |
| `notifications` | Notifications: manage notification preferences | 3 |
| `partner` | Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates | 13 |
| `passkeyV2` | PasskeyV2: passkey-based MFA management | 6 |
| `pmg` | HiTechCloudPMG: mail filtering configuration and management | 4 |
| `proxmox` | HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth | 10 |
| `proxmoxBackup` | Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token | 9 |
| `serviceStatus` | Service Status: list and manage service statuses | 2 |
| `services` | Services: list, details, cancel, renew, billing cycle | 9 |
| `ssl` | SSL Certificates: list, order, download certificates | 6 |
| `support` | Support: tickets, departments, news, knowledgebase | 13 |
| `urlShortener` | URL Shortener: shorten URLs, manage links, stats | 6 |
| `users` | User Profile: view/update account details, logs | 3 |
| `vcloudstack` | vCloudStack Public Cloud: rescue, unrescue, console, usage | 4 |
| `virtualizor` | Virtualizor: VPS management via Virtualizor panel | 4 |
| `vneidekyc` | VNeIDEKYC: eKYC identity verification and organization verification | 16 |
| `willExpired` | WillExpired: expiring services and domains management | 10 |

## License

MIT
