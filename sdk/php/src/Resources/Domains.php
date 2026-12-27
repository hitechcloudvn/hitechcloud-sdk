<?php

namespace HiTechCloud\SDK\Resources;

class Domains extends BaseResource
{
    /**
     * WHOIS lookup
     */
    public function whois(string $domain): array
    {
        return $this->http->get('/whois/' . $domain);
    }

    /**
     * List domains
     */
    public function list(array $params = []): array
    {
        return $this->http->get('/domain', $params);
    }

    /**
     * Get domain
     */
    public function get(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId);
    }

    /**
     * Get domain by name
     */
    public function getByName(string $name): array
    {
        return $this->http->get('/domain/name/' . $name);
    }

    /**
     * Get nameservers
     */
    public function getNameservers(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/ns');
    }

    /**
     * Set nameservers
     */
    public function setNameservers(int $domainId, array $data): array
    {
        return $this->http->put('/domain/' . $domainId . '/ns', $data);
    }

    /**
     * Get EPP code
     */
    public function getEppCode(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/epp');
    }

    /**
     * Sync domain
     */
    public function sync(int $domainId): array
    {
        return $this->http->post('/domain/' . $domainId . '/sync');
    }

    /**
     * Get registrar lock
     */
    public function getRegLock(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/reglock');
    }

    /**
     * Set registrar lock
     */
    public function setRegLock(int $domainId, array $data): array
    {
        return $this->http->put('/domain/' . $domainId . '/reglock', $data);
    }

    /**
     * Toggle ID protection
     */
    public function toggleIdProtection(int $domainId, array $data): array
    {
        return $this->http->put('/domain/' . $domainId . '/idprotection', $data);
    }

    /**
     * Get domain contacts
     */
    public function getContacts(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/contact');
    }

    /**
     * Set domain contacts
     */
    public function setContacts(int $domainId, array $data): array
    {
        return $this->http->put('/domain/' . $domainId . '/contact', $data);
    }

    /**
     * Get email forwarding
     */
    public function getEmailForwarding(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/emforwarding');
    }

    /**
     * Set email forwarding
     */
    public function setEmailForwarding(int $domainId, array $data): array
    {
        return $this->http->put('/domain/' . $domainId . '/emforwarding', $data);
    }

    /**
     * Check availability
     */
    public function checkAvailability(string $domain): array
    {
        return $this->http->post('/domain/lookup', ['name' => $domain]);
    }

    /**
     * List domain orders
     */
    public function listOrders(array $params = []): array
    {
        return $this->http->get('/domain/order', $params);
    }

    /**
     * Create domain order
     */
    public function createOrder(array $data): array
    {
        return $this->http->post('/domain/order', $data);
    }

    /**
     * Get order form
     */
    public function getOrderForm(int $orderId): array
    {
        return $this->http->get('/domain/order/' . $orderId . '/form');
    }

    /**
     * Renew domain
     */
    public function renew(int $domainId, array $data = []): array
    {
        return $this->http->post('/domain/' . $domainId . '/renew', $data);
    }

    /**
     * WHOIS lookup v2
     */
    public function whoisLookup(string $domain): array
    {
        return $this->http->get('/whoislookup/' . $domain);
    }

    /**
     * Get domain documents
     */
    public function getDocuments(int $domainId): array
    {
        return $this->http->get('/domain/' . $domainId . '/documents');
    }

}
