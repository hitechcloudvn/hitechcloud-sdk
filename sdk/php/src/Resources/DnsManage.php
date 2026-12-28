<?php

namespace HiTechCloud\SDK\Resources;

class DnsManage extends BaseResource
{
    /**
     * Register nameservers
     */
    public function registerNameservers(int $domainId, array $data): array
    {
        return $this->http->post('/domain/' . $domainId . '/reg', $data);
    }

    /**
     * Get DNS records
     */
    public function getRecords(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/dns');
    }

    /**
     * Create DNS record
     */
    public function createRecord(int $domainId, array $data): array
    {
        return $this->http->post('/domain/' . $domainId . '/dns', $data);
    }

    /**
     * Update DNS record
     */
    public function updateRecord(int $domainId, int $index, array $data): array
    {
        return $this->http->put('/domain/' . $domainId . '/dns/' . $index, $data);
    }

    /**
     * Delete DNS record
     */
    public function deleteRecord(int $domainId, int $index): array
    {
        return $this->http->delete('/domain/' . $domainId . '/dns/' . $index);
    }

    /**
     * Get record types
     */
    public function getRecordTypes(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/dns/types');
    }

    /**
     * Get DNSSEC flags
     */
    public function getDnssecFlags(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/dnssec/flags');
    }

    /**
     * Get DNSSEC records
     */
    public function getDnssec(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/dnssec');
    }

    /**
     * Create DNSSEC record
     */
    public function createDnssec(int $domainId, array $data): array
    {
        return $this->http->put('/domain/' . $domainId . '/dnssec', $data);
    }

    /**
     * Delete DNSSEC record
     */
    public function deleteDnssec(int $domainId, array $data): array
    {
        $key = (string) ($data['key'] ?? $data['id'] ?? '');
        if ($key === '') {
            throw new \InvalidArgumentException('deleteDnssec needs $data[\'key\'] (DELETE domain/{id}/dnssec/{key})');
        }
        $key = rawurlencode($key);
        return $this->http->delete('/domain/' . $domainId . '/dnssec/' . $key);
    }

}
