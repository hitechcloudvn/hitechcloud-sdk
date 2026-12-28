> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud SDK for PHP

Official PHP SDK for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api). Docs: <https://developers.hitechcloud.vn/sdk>

PHP 8.1+, Guzzle 7.

## Installation

```bash
composer require hitechcloud/sdk
```

## Base URL

| Preset | URL |
|--------|-----|
| `production` (default) | `https://api.hitechcloud.vn/api` |
| `ote` | `https://ote.hitechcloud.vn/api` (sandbox, demo `demo@ote.hitechcloud.vn` / `ote-demo-2026`) |
| `legacy` / `my` | `https://api.hitechcloud.vn/api` (compatibility alias of `production`) |

The `/api` prefix is part of the base URL; paths never repeat it. `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`; HTTP clients often drop `Authorization` on redirects, so use the presets above.
Environment: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`, `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`, `HITECHCLOUD_PASSWORD`.

## Quick start

Create a personal access token at my.hitechcloud.vn → **API & MCP**.

```php
use HiTechCloud\SDK\HiTechCloud;

// 1. Personal access token (recommended): reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN
$client = new HiTechCloud();

// or explicitly: base URL / preset, username, password, token
$legacy = new HiTechCloud('legacy', null, null, 'hbuat_...');

$details = $client->users->getDetails();
$invoices = $client->billing->listInvoices()['invoices'];
$raw = $client->request('GET', '/balance'); // any endpoint, no /api prefix

foreach ($client->paginate('/tickets', 'tickets', ['perpage' => 50]) as $ticket) {
    echo $ticket['subject'], PHP_EOL;
}
```

## Authentication

```php
// 2. Email + password (lazy login, refresh once on 401)
$ote = new HiTechCloud('ote', 'demo@ote.hitechcloud.vn', 'ote-demo-2026');

// 3. Two-factor: supply a code or a handler
$client->login('you@example.com', 'secret', null, fn (array $challenge): string => readline('Code: '));
```

Personal access tokens (`hbuat_...`) are never refreshed. JWTs from `/login` are refreshed once on `401` via `POST /token`, then the request is retried once.

## Errors and retries

```php
use HiTechCloud\SDK\HiTechCloudException;
use HiTechCloud\SDK\RateLimitException;

try {
    $client->services->get(123);
} catch (RateLimitException $e) {
    echo 'retry after ', $e->getRetryAfter();
} catch (HiTechCloudException $e) {
    echo $e->getStatusCode(), ' ', json_encode($e->getBody());
}
```

`429` is retried for every method and `502`/`503`/`504`/network errors only for `GET`/`HEAD`, honouring `Retry-After` (else exponential backoff with jitter), at most `maxRetries` times and never waiting longer than the retry-delay cap.

## Options

constructor `($baseUrl, $username, $password, $token, $timeout = 30, $maxRetries = 3, $options)`; `$options`: `refreshToken`, `twoFactorCode`, `onTwoFactor`, `maxRetryDelay`, `userAgent`, `handler` (Guzzle)

## Development

```bash
composer install
vendor/bin/phpunit
```

The live read-only test runs only when `HITECHCLOUD_TOKEN` or `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD` is set.

## Endpoints not in the User API (2.3.0)

Every call matches the User API spec (`openapi.json`, checked in CI by `tools/check_spec_paths.py`). Methods whose endpoint does not exist in the User API are kept for compatibility but are deprecated and throw `HiTechCloud\SDK\EndpointNotAvailableException` (a subclass of `HiTechCloudException`) without sending a request: Proxmox Backup (`pbs*`), Email MFA v2, Passkey v2, VNeID eKYC, and the VM-level disk usage, storage, images, add/delete IP, rDNS, hostname and rebuild-network calls of Cloud Instance / Cloud Service. Use the service-level calls instead where they exist (Network Services rDNS, Bare Metal hostname). Remapped to the spec: domain sync (POST), email forwarding (`/domain/{id}/emforwarding`), availability (`POST /domain/lookup`), DNSSEC add (PUT) and delete (`/dnssec/{key}`), bare-metal IP update (POST), power (`/service/{id}/poweron|poweroff|reboot`), bandwidth graphs (`/service/{id}/bandwidth`), interface IPs (`/vms/{vmid}/ips?iface=`).

## License

MIT
