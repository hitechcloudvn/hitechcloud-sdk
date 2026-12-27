<?php

declare(strict_types=1);

namespace HiTechCloud\SDK\Tests\Unit;

use GuzzleHttp\Handler\MockHandler;
use GuzzleHttp\HandlerStack;
use GuzzleHttp\Middleware;
use GuzzleHttp\Psr7\Response;
use HiTechCloud\SDK\AuthenticationException;
use HiTechCloud\SDK\Config;
use HiTechCloud\SDK\HiTechCloud;
use HiTechCloud\SDK\HttpClient;
use HiTechCloud\SDK\NotFoundException;
use HiTechCloud\SDK\RateLimitException;
use HiTechCloud\SDK\ServerException;
use HiTechCloud\SDK\TwoFactorRequiredException;
use PHPUnit\Framework\TestCase;
use Psr\Http\Message\RequestInterface;

final class HiTechCloudTest extends TestCase
{
    private const ENV = ['HITECHCLOUD_API_URL', 'HITECHCLOUD_TOKEN', 'HITECHCLOUD_REFRESH_TOKEN', 'HITECHCLOUD_USERNAME', 'HITECHCLOUD_PASSWORD'];

    /** @var list<array{request: RequestInterface}> */
    private array $history = [];
    /** @var list<float> */
    private array $sleeps = [];

    protected function setUp(): void
    {
        foreach (self::ENV as $name) {
            putenv($name);
        }
        $this->history = [];
        $this->sleeps = [];
    }

    /**
     * @param list<Response> $responses
     * @param array<string, mixed> $options
     */
    private function client(array $responses, ?string $token = 'hbuat_test', array $options = [], ?string $user = null, ?string $pass = null): HiTechCloud
    {
        $stack = HandlerStack::create(new MockHandler($responses));
        $stack->push(Middleware::history($this->history));
        $options += [
            'handler' => $stack,
            'sleep' => function (float $s): void {
                $this->sleeps[] = $s;
            },
            'random' => static fn (): float => 0.5,
        ];
        return new HiTechCloud('legacy', $user, $pass, $token, 30, 3, $options);
    }

    /** @param array<mixed>|string $body */
    private static function json(int $status, $body, array $headers = []): Response
    {
        return new Response($status, $headers + ['Content-Type' => 'application/json'], is_string($body) ? $body : (string) json_encode($body));
    }

    private function request(int $i): RequestInterface
    {
        return $this->history[$i]['request'];
    }

    public function testBaseUrlPresets(): void
    {
        $this->assertSame('https://api.hitechcloud.vn/api', Config::resolveBaseUrl());
        $this->assertSame('https://ote.hitechcloud.vn/api', Config::resolveBaseUrl('ote'));
        $this->assertSame('https://api.hitechcloud.vn/api', Config::resolveBaseUrl('legacy'));
        $this->assertSame('https://api.hitechcloud.vn/api', Config::resolveBaseUrl('MY'));
        $this->assertSame('https://example.test/api', Config::resolveBaseUrl('https://example.test/api/'));
        putenv('HITECHCLOUD_API_URL=ote');
        $this->assertSame('https://ote.hitechcloud.vn/api', Config::resolveBaseUrl());
        $this->expectException(\InvalidArgumentException::class);
        Config::resolveBaseUrl('nope');
    }

    public function testPathsHaveNoApiPrefixAndEnvToken(): void
    {
        putenv('HITECHCLOUD_TOKEN=hbuat_env');
        $client = $this->client([self::json(200, ['ticket' => []])], null);
        $client->support->getTicket('42');
        $req = $this->request(0);
        $this->assertSame('https://api.hitechcloud.vn/api/tickets/42', (string) $req->getUri());
        $this->assertSame('Bearer hbuat_env', $req->getHeaderLine('Authorization'));
        $this->assertStringStartsWith('hitechcloud-sdk-php/', $req->getHeaderLine('User-Agent'));
    }

    public function testRetryGetOn503WithRetryAfter(): void
    {
        $client = $this->client([
            self::json(503, ['error' => 'busy'], ['Retry-After' => '2']),
            self::json(502, []),
            self::json(200, ['services' => []]),
        ]);
        $this->assertSame(['services' => []], $client->services->list());
        $this->assertCount(3, $this->history);
        $this->assertSame([2.0, 0.75], $this->sleeps);
    }

    public function testNoRetryForPostOn503(): void
    {
        $client = $this->client([self::json(503, ['error' => 'down'])]);
        try {
            $client->request('POST', '/tickets', ['subject' => 'x']);
            $this->fail('expected ServerException');
        } catch (ServerException $e) {
            $this->assertSame(503, $e->getStatusCode());
        }
        $this->assertCount(1, $this->history);
    }

    public function testRateLimitBeyondCap(): void
    {
        $client = $this->client([self::json(429, ['error' => ['to_many_requests']], ['Retry-After' => '3600'])]);
        try {
            $client->users->getDetails();
            $this->fail('expected RateLimitException');
        } catch (RateLimitException $e) {
            $this->assertSame(3600, $e->getRetryAfter());
            $this->assertSame('to_many_requests', $e->getMessage());
        }
        $this->assertCount(1, $this->history);
    }

    public function testRetryStopsAfterMaxRetries(): void
    {
        $stack = HandlerStack::create(new MockHandler([new Response(504), new Response(504), new Response(504)]));
        $stack->push(Middleware::history($this->history));
        $http = new HttpClient('https://x.test', 30, 2, ['handler' => $stack, 'sleep' => static function (float $s): void {
        }]);
        $this->expectException(ServerException::class);
        try {
            $http->get('/x');
        } finally {
            $this->assertCount(3, $this->history);
        }
    }

    public function testParseRetryAfter(): void
    {
        $this->assertSame(5.0, HttpClient::parseRetryAfter('5'));
        $this->assertSame(10.0, HttpClient::parseRetryAfter('Thu, 01 Jan 2026 00:00:10 GMT', 1767225600));
        $this->assertNull(HttpClient::parseRetryAfter('soon'));
    }

    public function testLazyLoginAndRefreshOnceOn401(): void
    {
        $client = $this->client([
            self::json(200, ['token' => 'jwt1', 'refresh' => 'r1']),
            self::json(401, ['error' => ['invalid_token']]),
            self::json(200, ['token' => 'jwt2', 'refresh' => 'r2']),
            self::json(200, ['client' => ['id' => 1]]),
        ], null, [], 'u@example.com', 'p');
        $this->assertSame(['client' => ['id' => 1]], $client->users->getDetails());
        $this->assertSame(['username' => 'u@example.com', 'password' => 'p'], json_decode((string) $this->request(0)->getBody(), true));
        $this->assertSame('', $this->request(0)->getHeaderLine('Authorization'));
        $this->assertSame('Bearer jwt1', $this->request(1)->getHeaderLine('Authorization'));
        $this->assertSame('refresh_token=r1', $this->request(2)->getUri()->getQuery());
        $this->assertSame('Bearer jwt2', $this->request(3)->getHeaderLine('Authorization'));
        $this->assertSame('r2', $client->getRefreshToken());
    }

    public function testRefreshDoesNotLoop(): void
    {
        $client = $this->client([
            self::json(401, ['error' => 'unauthorized']),
            self::json(200, ['token' => 'jwt2', 'refresh' => 'r2']),
            self::json(401, ['error' => 'unauthorized']),
        ], 'jwt1', ['refreshToken' => 'r1']);
        $this->expectException(AuthenticationException::class);
        try {
            $client->users->getDetails();
        } finally {
            $this->assertCount(3, $this->history);
        }
    }

    public function testPersonalTokenIsNotRefreshed(): void
    {
        $client = $this->client([self::json(401, ['error' => 'invalid_token'])]);
        $this->expectException(AuthenticationException::class);
        try {
            $client->users->getDetails();
        } finally {
            $this->assertCount(1, $this->history);
        }
    }

    public function testTwoFactorRequiredWithoutCode(): void
    {
        $client = $this->client([self::json(401, ['error' => ['2fa_required']])], null);
        $this->expectException(TwoFactorRequiredException::class);
        $client->login('u@example.com', 'p');
    }

    public function testTwoFactorWithCallback(): void
    {
        $client = $this->client([
            self::json(200, ['mfa_required' => true, 'mfa_token' => 'abc']),
            self::json(200, ['token' => 'jwt', 'refresh' => 'r']),
        ], null);
        $result = $client->login('u@example.com', 'p', null, static fn (array $challenge): string => '123456');
        $this->assertSame('jwt', $result['token']);
        $this->assertSame(
            ['username' => 'u@example.com', 'password' => 'p', 'code' => '123456', 'mfa' => '123456', 'mfa_token' => 'abc'],
            json_decode((string) $this->request(1)->getBody(), true)
        );
        $this->assertSame('jwt', $client->getToken());
    }

    public function testLogoutClearsTokens(): void
    {
        $client = $this->client([self::json(200, ['status' => true])], 'jwt', ['refreshToken' => 'r']);
        $client->logout();
        $this->assertNull($client->getToken());
        $this->assertNull($client->getRefreshToken());
    }

    public function testNotFound(): void
    {
        $client = $this->client([self::json(404, ['error' => ['not_found']])]);
        try {
            $client->services->get(1);
            $this->fail('expected NotFoundException');
        } catch (NotFoundException $e) {
            $this->assertSame(404, $e->getStatusCode());
            $this->assertSame(['error' => ['not_found']], $e->getBody());
        }
    }

    public function testPaginate(): void
    {
        $client = $this->client([
            self::json(200, ['tickets' => [['id' => 1], ['id' => 2]], 'page' => ['current' => 0, 'total' => 2]]),
            self::json(200, ['tickets' => [['id' => 3]], 'page' => ['current' => 1, 'total' => 2]]),
        ]);
        $items = iterator_to_array($client->paginate('/tickets', 'tickets'), false);
        $this->assertSame([['id' => 1], ['id' => 2], ['id' => 3]], $items);
        $this->assertSame('page=0', $this->request(0)->getUri()->getQuery());
        $this->assertCount(2, $this->history);
    }

    public function testResourceGroupsKept(): void
    {
        $client = $this->client([]);
        foreach (['auth', 'users', 'services', 'domains', 'dnsManage', 'dns', 'ssl', 'billing', 'support', 'partner'] as $name) {
            $this->assertObjectHasProperty($name, $client);
        }
    }
}
