<?php

namespace HiTechCloud\SDK\Resources;

class ServiceStatus extends BaseResource
{
    /**
     * List statuses
     */
    public function list(array $params = []): array
    {
        return $this->http->get('/statuses', $params);
    }

    /**
     * Update status
     */
    public function update(int $statusId, array $data): array
    {
        return $this->http->put('/statuses/' . $serviceId, $data);
    }

}
