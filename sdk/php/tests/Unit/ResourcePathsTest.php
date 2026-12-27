<?php

declare(strict_types=1);

namespace HiTechCloud\SDK\Tests\Unit;

use GuzzleHttp\Handler\MockHandler;
use GuzzleHttp\HandlerStack;
use GuzzleHttp\Middleware;
use GuzzleHttp\Psr7\Response;
use HiTechCloud\SDK\HiTechCloud;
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
}
