<?php

declare(strict_types=1);

namespace HiTechCloud\SDK\Tests\Unit;

use GuzzleHttp\Handler\MockHandler;
use GuzzleHttp\HandlerStack;
use GuzzleHttp\Middleware;
use GuzzleHttp\Psr7\Response;
use HiTechCloud\SDK\EndpointNotAvailableException;
use HiTechCloud\SDK\HiTechCloud;
use HiTechCloud\SDK\HiTechCloudException;
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

/**
 * Regression test: resource methods must put their own ID arguments into the path
 * (several methods used an undefined $serviceId and produced "/domain//ns").
 */
final class ResourcePathsTest extends TestCase
{
    /** @return iterable<string, array{callable(HiTechCloud): mixed, string, string}> */
    public static function calls(): iterable
    {
        yield 'domain get' => [static fn (HiTechCloud $c) => $c->domains->get(47), 'GET', '/api/domain/47'];
        yield 'domain ns get' => [static fn (HiTechCloud $c) => $c->domains->getNameservers(47), 'GET', '/api/domain/47/ns'];
        yield 'domain ns set' => [static fn (HiTechCloud $c) => $c->domains->setNameservers(47, ['nameservers' => ['ns1.example.com']]), 'PUT', '/api/domain/47/ns'];
        yield 'domain epp' => [static fn (HiTechCloud $c) => $c->domains->getEppCode(47), 'GET', '/api/domain/47/epp'];
        yield 'domain sync' => [static fn (HiTechCloud $c) => $c->domains->sync(47), 'POST', '/api/domain/47/sync'];
        yield 'domain reglock' => [static fn (HiTechCloud $c) => $c->domains->setRegLock(47, ['switch' => true]), 'PUT', '/api/domain/47/reglock'];
        yield 'domain renew' => [static fn (HiTechCloud $c) => $c->domains->renew(47, ['years' => 1]), 'POST', '/api/domain/47/renew'];
        yield 'domain emforwarding' => [static fn (HiTechCloud $c) => $c->domains->getEmailForwarding(47), 'GET', '/api/domain/47/emforwarding'];
        yield 'domain lookup' => [static fn (HiTechCloud $c) => $c->domains->checkAvailability('example.com'), 'POST', '/api/domain/lookup'];
        yield 'domain dns' => [static fn (HiTechCloud $c) => $c->dnsManage->getRecords(47), 'GET', '/api/domain/47/dns'];
        yield 'domain dns update' => [static fn (HiTechCloud $c) => $c->dnsManage->updateRecord(47, 3, ['name' => 'www']), 'PUT', '/api/domain/47/dns/3'];
        yield 'domain dnssec add' => [static fn (HiTechCloud $c) => $c->dnsManage->createDnssec(47, ['key' => 'k']), 'PUT', '/api/domain/47/dnssec'];
        yield 'domain dnssec delete' => [static fn (HiTechCloud $c) => $c->dnsManage->deleteDnssec(47, ['key' => '9']), 'DELETE', '/api/domain/47/dnssec/9'];
        yield 'certificate get' => [static fn (HiTechCloud $c) => $c->ssl->get(300), 'GET', '/api/certificate/300'];
        yield 'certificate crt' => [static fn (HiTechCloud $c) => $c->ssl->getCrt(300), 'GET', '/api/certificate/300/crt'];
        yield 'invoice get' => [static fn (HiTechCloud $c) => $c->billing->getInvoice(9), 'GET', '/api/invoice/9'];
        yield 'contact get' => [static fn (HiTechCloud $c) => $c->contacts->get(5), 'GET', '/api/contact/5'];
        yield 'willexpired item' => [static fn (HiTechCloud $c) => $c->willExpired->getItem('domain', 7), 'GET', '/api/willexpired/domain/7'];
        yield 'bare metal reboot' => [static fn (HiTechCloud $c) => $c->bareMetal->powerAction(12, 'reboot'), 'POST', '/api/service/12/reboot'];
        yield 'bare metal off' => [static fn (HiTechCloud $c) => $c->bareMetal->powerAction(12, 'poweroff'), 'POST', '/api/service/12/poweroff'];
        yield 'bare metal on alias' => [static fn (HiTechCloud $c) => $c->bareMetal->powerAction(12, 'Start'), 'POST', '/api/service/12/poweron'];
        yield 'bare metal shutdown alias' => [static fn (HiTechCloud $c) => $c->bareMetal->powerAction(12, 'shutdown'), 'POST', '/api/service/12/poweroff'];
        yield 'bare metal restart alias' => [static fn (HiTechCloud $c) => $c->bareMetal->powerAction(12, 'restart'), 'POST', '/api/service/12/reboot'];
        yield 'bare metal update ip' => [static fn (HiTechCloud $c) => $c->bareMetal->updateIp(12, '10', ['domain' => 'h.example.vn']), 'POST', '/api/service/12/ips/10'];
        yield 'domain emforwarding set' => [static fn (HiTechCloud $c) => $c->domains->setEmailForwarding(47, ['from' => 'a', 'to' => 'b']), 'PUT', '/api/domain/47/emforwarding'];
        yield 'hosting bandwidth graphs' => [static fn (HiTechCloud $c) => $c->hosting->getBandwidthGraphs(12), 'GET', '/api/service/12/bandwidth'];
        yield 'vm interface ips' => [static fn (HiTechCloud $c) => $c->cloudInstance->getInterfaceIps(12, 3, 'eth0'), 'GET', '/api/service/12/vms/3/ips'];
    }

    /** @param callable(HiTechCloud): mixed $call */
    #[DataProvider('calls')]
    public function testPath(callable $call, string $method, string $path): void
    {
        $history = [];
        $stack = HandlerStack::create(new MockHandler([new Response(200, ['Content-Type' => 'application/json'], '{}')]));
        $stack->push(Middleware::history($history));
        $client = new HiTechCloud('production', null, null, 'hbuat_test', 30, 0, ['handler' => $stack]);
        $call($client);
        self::assertCount(1, $history);
        self::assertSame($method, $history[0]['request']->getMethod());
        self::assertSame($path, $history[0]['request']->getUri()->getPath());
    }

    public function testInterfaceIpsSendsIfaceQuery(): void
    {
        $history = [];
        $stack = HandlerStack::create(new MockHandler([new Response(200, ['Content-Type' => 'application/json'], '{}')]));
        $stack->push(Middleware::history($history));
        $client = new HiTechCloud('production', null, null, 'hbuat_test', 30, 0, ['handler' => $stack]);
        $client->cloudInstance->getInterfaceIps(12, 3, 'eth0');
        self::assertSame('iface=eth0', $history[0]['request']->getUri()->getQuery());
    }

    /** @return iterable<string, array{callable(HiTechCloud): mixed, class-string<\Throwable>}> */
    public static function rejected(): iterable
    {
        yield 'pbs' => [static fn (HiTechCloud $c) => $c->proxmoxBackup->getConnectionInfo(12), EndpointNotAvailableException::class];
        yield 'vm disk usage' => [static fn (HiTechCloud $c) => $c->cloudInstance->getDiskUsage(12, 3), EndpointNotAvailableException::class];
        yield 'vm rdns' => [static fn (HiTechCloud $c) => $c->cloudInstance->setRdns(12, 3, []), EndpointNotAvailableException::class];
        yield 'vm add ip' => [static fn (HiTechCloud $c) => $c->cloudInstance->addIp(12, 3, []), EndpointNotAvailableException::class];
        yield 'vm hostname' => [static fn (HiTechCloud $c) => $c->cloudService->setHostname(12, 3, []), EndpointNotAvailableException::class];
        yield 'email mfa v2' => [static fn (HiTechCloud $c) => $c->emailMfaV2->sendCode([]), EndpointNotAvailableException::class];
        yield 'passkey v2' => [static fn (HiTechCloud $c) => $c->passkeyV2->getMfaStatus('client', 1), EndpointNotAvailableException::class];
        yield 'vneid ekyc' => [static fn (HiTechCloud $c) => $c->vneidekyc->getClientStatus(1), EndpointNotAvailableException::class];
        yield 'bad power action' => [static fn (HiTechCloud $c) => $c->bareMetal->powerAction(12, 'explode'), \InvalidArgumentException::class];
        yield 'dnssec delete without key' => [static fn (HiTechCloud $c) => $c->dnsManage->deleteDnssec(47, []), \InvalidArgumentException::class];
    }

    /**
     * @param callable(HiTechCloud): mixed $call
     * @param class-string<\Throwable> $exception
     */
    #[DataProvider('rejected')]
    public function testRejectedWithoutRequest(callable $call, string $exception): void
    {
        $history = [];
        $stack = HandlerStack::create(new MockHandler([]));
        $stack->push(Middleware::history($history));
        $client = new HiTechCloud('production', null, null, 'hbuat_test', 30, 0, ['handler' => $stack]);
        try {
            $call($client);
            self::fail('expected ' . $exception);
        } catch (\Throwable $e) {
            self::assertInstanceOf($exception, $e);
            if ($e instanceof EndpointNotAvailableException) {
                self::assertInstanceOf(HiTechCloudException::class, $e);
                self::assertStringContainsString('not available in the HiTechCloud User API', $e->getMessage());
            }
        }
        self::assertCount(0, $history);
    }
}
