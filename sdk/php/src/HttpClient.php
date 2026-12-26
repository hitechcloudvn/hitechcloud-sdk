<?php

declare(strict_types=1);

namespace HiTechCloud\SDK;

use GuzzleHttp\Client;
use GuzzleHttp\Exception\ConnectException;
use GuzzleHttp\Exception\GuzzleException;
use GuzzleHttp\HandlerStack;
use Psr\Http\Message\ResponseInterface;

/**
 * Authenticated transport shared by all resources: timeout, bounded retries
 * (429 for any method; 502/503/504 and network errors for GET/HEAD only),
 * lazy password login, a second-factor step and one refresh on 401.
 */
class HttpClient
{
    public const VERSION = '2.0.0';
    public const USER_AGENT = 'hitechcloud-sdk-php/' . self::VERSION;
    private const RETRYABLE = [429, 502, 503, 504];
    private const IDEMPOTENT = ['GET', 'HEAD', 'OPTIONS'];
    private const TWO_FACTOR_KEY = '/^(mfa|2fa|tfa|twofa|two_?factor|otp|totp)(_?(required|enabled|needed|pending))?$/i';
    private const TWO_FACTOR_FLAG = '/^(requires?|need|needs)_?(mfa|2fa|tfa|two_?factor|otp|totp)$/i';
    private const TWO_FACTOR_TEXT = '/(2fa|mfa|tfa|two[ _-]?factor|\botp\b|totp|authenticator|verification code)/i';
    private const CHALLENGE_FIELDS = ['mfa_token', 'tfa_token', 'challenge', 'challenge_id', 'login_token', 'session', 'session_id'];

    private Client $client;
    private string $baseUrl;
    private ?string $token = null;
    private ?string $refreshToken = null;
    private ?string $username = null;
    private ?string $password = null;
    /** @var (callable(array<string, mixed>): string)|null */
    private $twoFactorHandler = null;
    private ?string $twoFactorCode = null;
    private int $maxRetries;
    private float $maxRetryDelay;
    private float $baseDelay = 0.5;
    /** @var callable(float): void */
    private $sleep;
    /** @var callable(): float */
    private $random;

    /**
     * @param array{handler?: HandlerStack|callable, sleep?: callable(float): void, random?: callable(): float,
     *     maxRetryDelay?: float, userAgent?: string} $options
     */
    public function __construct(string $baseUrl, float $timeout = 30, int $maxRetries = 3, array $options = [])
    {
        $this->baseUrl = rtrim($baseUrl, '/');
        $this->maxRetries = $maxRetries;
        $this->maxRetryDelay = (float) ($options['maxRetryDelay'] ?? 30);
        $this->sleep = $options['sleep'] ?? static function (float $seconds): void {
            usleep((int) round($seconds * 1_000_000));
        };
        $this->random = $options['random'] ?? static fn (): float => mt_rand() / mt_getrandmax();
        $config = [
            'timeout' => $timeout,
            'http_errors' => false,
            'headers' => [
                'Accept' => 'application/json',
                'User-Agent' => isset($options['userAgent']) ? self::USER_AGENT . ' ' . $options['userAgent'] : self::USER_AGENT,
            ],
        ];
        if (isset($options['handler'])) {
            $config['handler'] = $options['handler'];
        }
        $this->client = new Client($config);
    }

    public function getBaseUrl(): string
    {
        return $this->baseUrl;
    }

    public function setToken(?string $token, ?string $refreshToken = null): void
    {
        $this->token = $token;
        if ($refreshToken !== null) {
            $this->refreshToken = $refreshToken;
        }
    }

    public function clearToken(): void
    {
        $this->token = null;
        $this->refreshToken = null;
    }

    public function getToken(): ?string
    {
        return $this->token;
    }

    public function getRefreshToken(): ?string
    {
        return $this->refreshToken;
    }

    public function setCredentials(?string $username, ?string $password): void
    {
        $this->username = $username;
        $this->password = $password;
    }

    /** @param (callable(array<string, mixed>): string)|null $handler */
    public function setTwoFactor(?string $code, ?callable $handler): void
    {
        $this->twoFactorCode = $code;
        $this->twoFactorHandler = $handler;
    }

    /** Parse a Retry-After value (seconds or HTTP date) into seconds. */
    public static function parseRetryAfter(?string $value, ?int $now = null): ?float
    {
        if ($value === null || trim($value) === '') {
            return null;
        }
        $value = trim($value);
        if (is_numeric($value)) {
            return max(0.0, (float) $value);
        }
        $time = strtotime($value);
        if ($time === false) {
            return null;
        }
        return (float) max(0, $time - ($now ?? time()));
    }

    public function backoff(int $attempt): float
    {
        $exp = min($this->maxRetryDelay, $this->baseDelay * (2 ** $attempt));
        return $exp / 2 + ($this->random)() * ($exp / 2);
    }

    /**
     * One logical request with retries; never throws for HTTP status codes.
     *
     * @param array<string, mixed>|null $body
     * @param array<string, mixed> $query
     * @param string|false|null $token null = stored token, false = no Authorization header
     * @return array{status: int, headers: array<string, string>, body: mixed}
     */
    public function send(string $method, string $path, ?array $body = null, array $query = [], $token = null): array
    {
        $method = strtoupper($method);
        $url = $this->baseUrl . (str_starts_with($path, '/') ? $path : '/' . $path);
        $options = [];
        $query = array_filter($query, static fn ($v): bool => $v !== null);
        if ($query !== []) {
            $options['query'] = $query;
        }
        if ($body !== null) {
            $options['json'] = $body;
        }
        $bearer = $token === null ? $this->token : ($token === false ? null : $token);
        if ($bearer !== null && $bearer !== '') {
            $options['headers'] = ['Authorization' => 'Bearer ' . $bearer];
        }
        $idempotent = in_array($method, self::IDEMPOTENT, true);
        for ($attempt = 0; ; $attempt++) {
            try {
                $response = $this->client->request($method, $url, $options);
            } catch (ConnectException $e) {
                if ($idempotent && $attempt < $this->maxRetries) {
                    ($this->sleep)($this->backoff($attempt));
                    continue;
                }
                throw new NetworkException('Network error: ' . $e->getMessage(), 0, null, [], $e);
            } catch (GuzzleException $e) {
                throw new NetworkException('Request failed: ' . $e->getMessage(), 0, null, [], $e);
            }
            $status = $response->getStatusCode();
            if (in_array($status, self::RETRYABLE, true) && $attempt < $this->maxRetries && ($status === 429 || $idempotent)) {
                $delay = self::parseRetryAfter($response->getHeaderLine('Retry-After')) ?? $this->backoff($attempt);
                if ($delay <= $this->maxRetryDelay) {
                    ($this->sleep)($delay);
                    continue;
                }
            }
            return ['status' => $status, 'headers' => self::headers($response), 'body' => self::decode($response)];
        }
    }

    /** @return array<string, string> */
    private static function headers(ResponseInterface $response): array
    {
        $out = [];
        foreach ($response->getHeaders() as $name => $values) {
            $out[strtolower((string) $name)] = implode(', ', $values);
        }
        return $out;
    }

    /** @return mixed */
    private static function decode(ResponseInterface $response)
    {
        $text = (string) $response->getBody();
        if ($text === '') {
            return null;
        }
        try {
            return json_decode($text, true, 512, JSON_THROW_ON_ERROR);
        } catch (\JsonException) {
            return $text;
        }
    }

    /**
     * @param array{status: int, headers: array<string, string>, body: mixed} $raw
     * @return array<mixed>
     */
    public static function unwrap(array $raw): array
    {
        $status = $raw['status'];
        $body = $raw['body'];
        if ($status >= 400) {
            throw self::error($status, $body, $raw['headers']);
        }
        if ($body === null) {
            return [];
        }
        return is_array($body) ? $body : ['data' => $body];
    }

    /**
     * @param mixed $body
     * @param array<string, string> $headers
     */
    private static function error(int $status, $body, array $headers): HiTechCloudException
    {
        $message = "HTTP {$status}";
        if (is_array($body)) {
            $candidate = $body['error'] ?? $body['message'] ?? $body['errors'] ?? null;
            if (is_string($candidate) && $candidate !== '') {
                $message = $candidate;
            } elseif (is_array($candidate) && $candidate !== []) {
                $message = implode('; ', array_map(static fn ($v): string => is_scalar($v) ? (string) $v : (string) json_encode($v), $candidate));
            }
        }
        if ($status === 401) {
            return new AuthenticationException($message, $body, 401, $headers);
        }
        if ($status === 403) {
            return new AuthorizationException($message, $body, $headers);
        }
        if ($status === 404) {
            return new NotFoundException($message, $body, $headers);
        }
        if ($status === 400 || $status === 422) {
            return new ValidationException($message, $body, $status, $headers);
        }
        if ($status === 429) {
            $retry = self::parseRetryAfter($headers['retry-after'] ?? null);
            $reset = self::parseRetryAfter($headers['x-ratelimit-reset'] ?? null);
            if ($retry === null && $reset !== null && $reset <= 86400) {
                $retry = $reset;
            }
            return new RateLimitException($message, $retry === null ? null : (int) ceil($retry), $body, $headers);
        }
        if ($status >= 500) {
            return new ServerException($message, $status, $body, $headers);
        }
        return new HiTechCloudException($message, $status, $body, $headers);
    }

    /** @param mixed $body */
    public static function isTwoFactorChallenge($body): bool
    {
        if (!is_array($body)) {
            return false;
        }
        if (isset($body['token']) && is_string($body['token']) && $body['token'] !== '') {
            return false;
        }
        foreach ($body as $key => $value) {
            $key = (string) $key;
            if ((preg_match(self::TWO_FACTOR_KEY, $key) || preg_match(self::TWO_FACTOR_FLAG, $key))
                && $value !== false && $value !== null && $value !== 0) {
                return true;
            }
        }
        foreach (['error', 'message', 'errors'] as $key) {
            foreach ((array) ($body[$key] ?? []) as $message) {
                if (is_string($message) && preg_match(self::TWO_FACTOR_TEXT, $message)) {
                    return true;
                }
            }
        }
        return false;
    }

    /**
     * POST /login, handling a second-factor step when the server asks for one; stores the token pair.
     *
     * @param (callable(array<string, mixed>): string)|null $onTwoFactor
     * @return array<mixed>
     */
    public function login(string $username, string $password, ?string $code = null, ?callable $onTwoFactor = null): array
    {
        $this->setCredentials($username, $password);
        $first = $this->send('POST', '/login', ['username' => $username, 'password' => $password], [], false);
        $raw = $first;
        if (self::isTwoFactorChallenge($first['body'])) {
            /** @var array<string, mixed> $challenge */
            $challenge = is_array($first['body']) ? $first['body'] : [];
            $handler = $onTwoFactor ?? $this->twoFactorHandler;
            $code = $code ?? $this->twoFactorCode ?? ($handler !== null ? (string) $handler($challenge) : null);
            if ($code === null || $code === '') {
                throw new TwoFactorRequiredException(
                    'Two-factor authentication required: pass a code or a two-factor handler',
                    $first['body'],
                    $first['status'],
                    $first['headers']
                );
            }
            $body = ['username' => $username, 'password' => $password, 'code' => $code, 'mfa' => $code];
            foreach (self::CHALLENGE_FIELDS as $field) {
                if (array_key_exists($field, $challenge)) {
                    $body[$field] = $challenge[$field];
                }
            }
            $raw = $this->send('POST', '/login', $body, [], false);
        }
        return $this->store(self::unwrap($raw));
    }

    /**
     * @param array<mixed> $result
     * @return array<mixed>
     */
    private function store(array $result): array
    {
        $token = $result['token'] ?? null;
        if (!is_string($token) || $token === '') {
            throw new AuthenticationException('Response did not contain a token', $result, 200);
        }
        $refresh = $result['refresh'] ?? $result['refresh_token'] ?? null;
        $this->token = $token;
        $this->refreshToken = is_string($refresh) && $refresh !== '' ? $refresh : null;
        return $result;
    }

    /**
     * Exchange the refresh token for a new pair (POST /token).
     *
     * @return array<mixed>
     */
    public function refresh(): array
    {
        if ($this->refreshToken === null) {
            throw new AuthenticationException('No refresh token available');
        }
        $rt = $this->refreshToken;
        return $this->store(self::unwrap($this->send('POST', '/token', ['refresh_token' => $rt], ['refresh_token' => $rt], false)));
    }

    private function recover(?string $failed): bool
    {
        if ($failed !== null && str_starts_with($failed, 'hbuat_')) {
            return false;
        }
        try {
            if ($this->refreshToken !== null) {
                $this->refresh();
                return true;
            }
            if ($this->username !== null && $this->password !== null) {
                $this->login($this->username, $this->password);
                return true;
            }
        } catch (TwoFactorRequiredException $e) {
            throw $e;
        } catch (HiTechCloudException) {
            return false;
        }
        return false;
    }

    /**
     * Authenticated request: lazy login, one refresh + retry on 401.
     *
     * @param array<string, mixed>|null $body
     * @param array<string, mixed> $query
     * @return array<mixed>
     */
    public function request(string $method, string $path, ?array $body = null, array $query = []): array
    {
        if ($this->token === null && $this->username !== null && $this->password !== null) {
            $this->login($this->username, $this->password);
        }
        $used = $this->token;
        $raw = $this->send($method, $path, $body, $query);
        if ($raw['status'] === 401 && $this->recover($used)) {
            $raw = $this->send($method, $path, $body, $query);
        }
        return self::unwrap($raw);
    }

    /**
     * @param array<string, mixed> $params
     * @return array<mixed>
     */
    public function get(string $path, array $params = []): array
    {
        return $this->request('GET', $path, null, $params);
    }

    /**
     * @param array<string, mixed> $data
     * @return array<mixed>
     */
    public function post(string $path, array $data = []): array
    {
        return $this->request('POST', $path, $data === [] ? null : $data);
    }

    /**
     * @param array<string, mixed> $data
     * @return array<mixed>
     */
    public function put(string $path, array $data = []): array
    {
        return $this->request('PUT', $path, $data === [] ? null : $data);
    }

    /**
     * @param array<string, mixed> $data
     * @return array<mixed>
     */
    public function delete(string $path, array $data = []): array
    {
        return $this->request('DELETE', $path, $data === [] ? null : $data);
    }
}
