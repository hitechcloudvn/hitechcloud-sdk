<?php

namespace HiTechCloud\SDK\Resources;

class NetworkServices extends BaseResource
{
    /**
     * Get IPs
     */
    public function getIps(int $serviceId): array
    {
        return $this->http->get('/service/' . $serviceId . '/ip');
    }

    /**
     * Get rDNS
     */
    public function getRdns(int $serviceId): array
    {
        return $this->http->get('/service/' . $serviceId . '/rdns');
    }

    /**
     * Set rDNS
     */
    public function setRdns(int $serviceId, array $data): array
    {
        return $this->http->post('/service/' . $serviceId . '/rdns', $data);
    }

}
