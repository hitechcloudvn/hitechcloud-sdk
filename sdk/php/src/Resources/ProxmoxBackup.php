<?php

namespace HiTechCloud\SDK\Resources;

class ProxmoxBackup extends BaseResource
{
    /**
     * Get connection info
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getConnectionInfo(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::getConnectionInfo', 'GET service/{id}/pbs', 'use the client area');
    }

    /**
     * Get credentials
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getCredentials(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::getCredentials', 'GET service/{id}/pbs/credentials', 'use the client area');
    }

    /**
     * Get usage
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getUsage(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::getUsage', 'GET service/{id}/pbs/usage', 'use the client area');
    }

    /**
     * Get metrics
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getMetrics(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::getMetrics', 'GET service/{id}/pbs/metrics', 'use the client area');
    }

    /**
     * List snapshots
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function listSnapshots(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::listSnapshots', 'GET service/{id}/pbs/snapshots', 'use the client area');
    }

    /**
     * List groups
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function listGroups(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::listGroups', 'GET service/{id}/pbs/groups', 'use the client area');
    }

    /**
     * Change password
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function changePassword(int $serviceId, array $data): array
    {
        return $this->notAvailable('ProxmoxBackup::changePassword', 'POST service/{id}/pbs/password', 'use the client area');
    }

    /**
     * Rotate token
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function rotateToken(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::rotateToken', 'POST service/{id}/pbs/token', 'use the client area');
    }

    /**
     * Revoke token
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function revokeToken(int $serviceId): array
    {
        return $this->notAvailable('ProxmoxBackup::revokeToken', 'DELETE service/{id}/pbs/token', 'use the client area');
    }

}
