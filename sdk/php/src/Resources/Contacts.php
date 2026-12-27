<?php

namespace HiTechCloud\SDK\Resources;

class Contacts extends BaseResource
{
    /**
     * List contacts
     */
    public function list(array $params = []): array
    {
        return $this->http->get('/contact', $params);
    }

    /**
     * Create contact
     */
    public function create(array $data): array
    {
        return $this->http->post('/contact', $data);
    }

    /**
     * Get contact privileges
     */
    public function getPrivileges(): array
    {
        return $this->http->get('/contact/privileges');
    }

    /**
     * Get contact
     */
    public function get(int $contactId): array
    {
        return $this->http->get('/contact/' . $contactId);
    }

    /**
     * Update contact
     */
    public function update(int $contactId, array $data): array
    {
        return $this->http->put('/contact/' . $contactId, $data);
    }

}
