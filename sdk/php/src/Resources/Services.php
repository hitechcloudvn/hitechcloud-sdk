<?php

namespace HiTechCloud\SDK\Resources;

class Services extends BaseResource
{
    /**
     * List services
     */
    public function list(array $params = []): array
    {
        return $this->http->get('/service', $params);
    }

    /**
     * Get service
     */
    public function get(int $serviceId): array
    {
        return $this->http->get('/service/' . $serviceId);
    }

    /**
     * Get service methods
     */
    public function getMethods(int $serviceId): array
    {
        return $this->http->get('/service/' . $serviceId . '/methods');
    }

    /**
     * Cancel service
     */
    public function cancel(int $serviceId, array $data = []): array
    {
        return $this->http->post('/service/' . $serviceId . '/cancel', $data);
    }

    /**
     * Get service label
     */
    public function getLabel(int $serviceId): array
    {
        return $this->http->get('/service/' . $serviceId . '/label');
    }

    /**
     * Set service label
     */
    public function setLabel(int $serviceId, array $data): array
    {
        return $this->http->post('/service/' . $serviceId . '/label', $data);
    }

    /**
     * Renew service
     */
    public function renew(int $serviceId): array
    {
        return $this->http->post('/service/' . $serviceId . '/renew');
    }

    /**
     * Get service cycle
     */
    public function getCycle(int $serviceId): array
    {
        return $this->http->get('/service/' . $serviceId . '/cycle');
    }

    /**
     * Set service cycle
     */
    public function setCycle(int $serviceId, array $data): array
    {
        return $this->http->post('/service/' . $serviceId . '/cycle', $data);
    }

}
