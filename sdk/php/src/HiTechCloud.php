<?php

declare(strict_types=1);

namespace HiTechCloud\SDK;

/**
 * Client for the HiTechCloud User API.
 *
 * Base URL: preset name (production = https://api.hitechcloud.vn/api, ote = https://ote.hitechcloud.vn/api,
 * legacy = https://api.hitechcloud.vn/api) or URL; null reads HITECHCLOUD_API_URL, then production.
 * Token: personal access token hbuat_... (recommended) or JWT; null reads HITECHCLOUD_TOKEN.
 */
class HiTechCloud
{
    public const VERSION = HttpClient::VERSION;
    public const PRODUCTION_URL = 'https://api.hitechcloud.vn/api';
    public const OTE_URL = 'https://ote.hitechcloud.vn/api';
    public const LEGACY_URL = 'https://api.hitechcloud.vn/api';

    private HttpClient $http;

    public Resources\Auth $auth;
    public Resources\Users $users;
    public Resources\Services $services;
    public Resources\Domains $domains;
    public Resources\DnsManage $dnsManage;
    public Resources\Dns $dns;
    public Resources\Ssl $ssl;
    public Resources\Billing $billing;
    public Resources\Support $support;
    public Resources\Contacts $contacts;
    public Resources\Cart $cart;
    public Resources\Notifications $notifications;
    public Resources\Affiliate $affiliate;
    public Resources\CloudGpu $cloudGpu;
    public Resources\Virtualizor $virtualizor;
    public Resources\CloudService $cloudService;
    public Resources\NetworkServices $networkServices;
    public Resources\ServiceStatus $serviceStatus;
    public Resources\BareMetal $bareMetal;
    public Resources\Collocation $collocation;
    public Resources\VCloudStack $vcloudstack;
    public Resources\Hosting $hosting;
    public Resources\LocationV2 $locationV2;
    public Resources\CloudInstance $cloudInstance;
    public Resources\CloudVm $cloudVm;
    public Resources\AffiliatesAdvanced $affiliatesAdvanced;
    public Resources\AiFactory $aiFactory;
    public Resources\PasskeyV2 $passkeyV2;
    public Resources\EmailMfaV2 $emailMfaV2;
    public Resources\VNeIdeKyc $vneidekyc;
    public Resources\WillExpired $willExpired;
    public Resources\UrlShortener $urlShortener;
    public Resources\ProxmoxBackup $proxmoxBackup;
    public Resources\CephS3 $cephS3;
    public Resources\Pmg $pmg;
    public Resources\Proxmox $proxmox;
    public Resources\Ipam $ipam;
    public Resources\Partner $partner;

    /**
     * @param array{refreshToken?: string, twoFactorCode?: string, onTwoFactor?: callable(array<string, mixed>): string,
     *     maxRetryDelay?: float, userAgent?: string, handler?: \GuzzleHttp\HandlerStack|callable,
     *     sleep?: callable(float): void, random?: callable(): float} $options
     */
    public function __construct(
        ?string $baseUrl = null,
        ?string $username = null,
        ?string $password = null,
        ?string $token = null,
        float $timeout = 30,
        int $maxRetries = 3,
        array $options = []
    ) {
        $this->http = new HttpClient(Config::resolveBaseUrl($baseUrl), $timeout, $maxRetries, $options);
        $token = $token ?? Config::env(Config::ENV_TOKEN);
        $this->http->setToken($token, $options['refreshToken'] ?? Config::env(Config::ENV_REFRESH_TOKEN));
        if ($token === null && $username === null) {
            $username = Config::env(Config::ENV_USERNAME);
            $password = Config::env(Config::ENV_PASSWORD);
        }
        // Password login happens lazily, on the first request.
        $this->http->setCredentials($username, $password);
        $this->http->setTwoFactor($options['twoFactorCode'] ?? null, $options['onTwoFactor'] ?? null);

        $this->auth = new Resources\Auth($this->http);
        $this->users = new Resources\Users($this->http);
        $this->services = new Resources\Services($this->http);
        $this->domains = new Resources\Domains($this->http);
        $this->dnsManage = new Resources\DnsManage($this->http);
        $this->dns = new Resources\Dns($this->http);
        $this->ssl = new Resources\Ssl($this->http);
        $this->billing = new Resources\Billing($this->http);
        $this->support = new Resources\Support($this->http);
        $this->contacts = new Resources\Contacts($this->http);
        $this->cart = new Resources\Cart($this->http);
        $this->notifications = new Resources\Notifications($this->http);
        $this->affiliate = new Resources\Affiliate($this->http);
        $this->cloudGpu = new Resources\CloudGpu($this->http);
        $this->virtualizor = new Resources\Virtualizor($this->http);
        $this->cloudService = new Resources\CloudService($this->http);
        $this->networkServices = new Resources\NetworkServices($this->http);
        $this->serviceStatus = new Resources\ServiceStatus($this->http);
        $this->bareMetal = new Resources\BareMetal($this->http);
        $this->collocation = new Resources\Collocation($this->http);
        $this->vcloudstack = new Resources\VCloudStack($this->http);
        $this->hosting = new Resources\Hosting($this->http);
        $this->locationV2 = new Resources\LocationV2($this->http);
        $this->cloudInstance = new Resources\CloudInstance($this->http);
        $this->cloudVm = new Resources\CloudVm($this->http);
        $this->affiliatesAdvanced = new Resources\AffiliatesAdvanced($this->http);
        $this->aiFactory = new Resources\AiFactory($this->http);
        $this->passkeyV2 = new Resources\PasskeyV2($this->http);
        $this->emailMfaV2 = new Resources\EmailMfaV2($this->http);
        $this->vneidekyc = new Resources\VNeIdeKyc($this->http);
        $this->willExpired = new Resources\WillExpired($this->http);
        $this->urlShortener = new Resources\UrlShortener($this->http);
        $this->proxmoxBackup = new Resources\ProxmoxBackup($this->http);
        $this->cephS3 = new Resources\CephS3($this->http);
        $this->pmg = new Resources\Pmg($this->http);
        $this->proxmox = new Resources\Proxmox($this->http);
        $this->ipam = new Resources\Ipam($this->http);
        $this->partner = new Resources\Partner($this->http);

    }

    public function getBaseUrl(): string
    {
        return $this->http->getBaseUrl();
    }

    public function getToken(): ?string
    {
        return $this->http->getToken();
    }

    public function getRefreshToken(): ?string
    {
        return $this->http->getRefreshToken();
    }

    public function setToken(?string $token, ?string $refreshToken = null): void
    {
        $this->http->setToken($token, $refreshToken);
    }

    /**
     * Log in with email and password (POST /login) and store the token pair.
     *
     * @param (callable(array<string, mixed>): string)|null $onTwoFactor
     * @return array<mixed>
     */
    public function login(string $username, string $password, ?string $code = null, ?callable $onTwoFactor = null): array
    {
        return $this->http->login($username, $password, $code, $onTwoFactor);
    }

    /**
     * Refresh the token pair now (POST /token). Done automatically on 401.
     *
     * @return array<mixed>
     */
    public function refresh(): array
    {
        return $this->http->refresh();
    }

    /**
     * Log out (POST /logout) and clear stored tokens, even on error.
     *
     * @return array<mixed>
     */
    public function logout(): array
    {
        try {
            return $this->http->post('/logout');
        } finally {
            $this->http->clearToken();
            $this->http->setCredentials(null, null);
        }
    }

    /**
     * Call any endpoint; the path has no /api prefix, e.g. request('GET', '/details').
     *
     * @param array<string, mixed>|null $body
     * @param array<string, mixed> $query
     * @return array<mixed>
     */
    public function request(string $method, string $path, ?array $body = null, array $query = []): array
    {
        return $this->http->request($method, $path, $body, $query);
    }

    /**
     * Iterate every item of a paged list (?page=N, pages counted from 0; pass 'perpage' in $query),
     * e.g. paginate('/tickets', 'tickets', ['perpage' => 50]). GET /tickets returns
     * ['tickets' => [...], 'page' => ['current' => 0, 'total' => 3]]. Stops after the last page
     * reported by page.total, on an empty or repeated page, or after $maxPages.
     *
     * @param array<string, mixed> $query
     * @return \Generator<int, mixed>
     */
    public function paginate(string $path, string $itemsKey, array $query = [], int $startPage = 0, int $maxPages = 100): \Generator
    {
        $previous = null;
        for ($page = $startPage; $page < $startPage + $maxPages; $page++) {
            $result = $this->http->get($path, $query + ['page' => $page]);
            $items = $result[$itemsKey] ?? null;
            if (!is_array($items) || $items === [] || $items === $previous) {
                return;
            }
            $previous = $items;
            yield from array_values($items);
            $info = $result['page'] ?? null;
            if (is_array($info) && is_int($info['total'] ?? null)) {
                $current = is_int($info['current'] ?? null) ? $info['current'] : $page;
                if ($current + 1 >= $info['total']) {
                    return;
                }
            }
        }
    }
}
