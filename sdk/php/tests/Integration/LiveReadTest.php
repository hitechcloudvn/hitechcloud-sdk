<?php

declare(strict_types=1);

namespace HiTechCloud\SDK\Tests\Integration;

use HiTechCloud\SDK\HiTechCloud;
use PHPUnit\Framework\TestCase;

/** Read-only live test; runs only when HITECHCLOUD_TOKEN or HITECHCLOUD_USERNAME/PASSWORD are set. */
final class LiveReadTest extends TestCase
{
    public function testReadEndpoints(): void
    {
        if (!getenv('HITECHCLOUD_TOKEN') && !(getenv('HITECHCLOUD_USERNAME') && getenv('HITECHCLOUD_PASSWORD'))) {
            $this->markTestSkipped('set HITECHCLOUD_TOKEN or HITECHCLOUD_USERNAME/HITECHCLOUD_PASSWORD to run');
        }
        $client = new HiTechCloud();
        $this->assertArrayHasKey('client', $client->users->getDetails());
        $this->assertIsArray($client->services->list());
        $this->assertIsArray($client->domains->list());
        $this->assertIsArray($client->billing->listInvoices());
        $this->assertIsArray($client->support->listTickets());
        $this->assertIsArray($client->billing->getBalance());
    }
}
