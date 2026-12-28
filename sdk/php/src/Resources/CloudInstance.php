<?php

namespace HiTechCloud\SDK\Resources;

class CloudInstance extends BaseResource
{
    /**
     * List VMs
     */
    public function list(int $serviceId): array
    {
        return $this->http->get('/service/' . $serviceId . '/vms');
    }

    /**
     * Create VM
     */
    public function create(int $serviceId, array $data): array
    {
        return $this->http->post('/service/' . $serviceId . '/vms', $data);
    }

    /**
     * Get VM
     */
    public function get(int $serviceId, int $vmId): array
    {
        return $this->http->get('/service/' . $serviceId . '/vms/' . $vmId);
    }

    /**
     * Delete VM
     */
    public function delete(int $serviceId, int $vmId): array
    {
        return $this->http->delete('/service/' . $serviceId . '/vms/' . $vmId);
    }

    /**
     * Update VM
     */
    public function update(int $serviceId, int $vmId, array $data): array
    {
        return $this->http->put('/service/' . $serviceId . '/vms/' . $vmId, $data);
    }

    /**
     * Stop VM
     */
    public function stop(int $serviceId, int $vmId): array
    {
        return $this->http->post('/service/' . $serviceId . '/vms/' . $vmId . '/stop');
    }

    /**
     * Start VM
     */
    public function start(int $serviceId, int $vmId): array
    {
        return $this->http->post('/service/' . $serviceId . '/vms/' . $vmId . '/start');
    }

    /**
     * Reboot VM
     */
    public function reboot(int $serviceId, int $vmId): array
    {
        return $this->http->post('/service/' . $serviceId . '/vms/' . $vmId . '/reboot');
    }

    /**
     * Reset password
     */
    public function resetPassword(int $serviceId, int $vmId, array $data): array
    {
        return $this->http->post('/service/' . $serviceId . '/vms/' . $vmId . '/resetpwd', $data);
    }

    /**
     * Rebuild VM
     */
    public function rebuild(int $serviceId, int $vmId, array $data): array
    {
        return $this->http->post('/service/' . $serviceId . '/vms/' . $vmId . '/rebuild', $data);
    }

    /**
     * List VM IPs
     */
    public function listIps(int $serviceId, int $vmId): array
    {
        return $this->http->get('/service/' . $serviceId . '/vms/' . $vmId . '/ips');
    }

    /**
     * Add IP
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function addIp(int $serviceId, int $vmId, array $data): array
    {
        return $this->notAvailable('CloudInstance::addIp', 'POST service/{id}/vms/{vmid}/ips', 'IPs are listed with CloudInstance::listIps; add/remove them in the client area');
    }

    /**
     * List interfaces
     */
    public function listInterfaces(int $serviceId, int $vmId): array
    {
        return $this->http->get('/service/' . $serviceId . '/vms/' . $vmId . '/interfaces');
    }

    /**
     * Get CPU usage
     */
    public function getCpuUsage(int $serviceId, int $vmId): array
    {
        return $this->http->get('/service/' . $serviceId . '/vms/' . $vmId . '/usage/cpu');
    }

    /**
     * Get network usage
     */
    public function getNetUsage(int $serviceId, int $vmId): array
    {
        return $this->http->get('/service/' . $serviceId . '/vms/' . $vmId . '/usage/net');
    }

    /**
     * Get disk usage
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getDiskUsage(int $serviceId, int $vmId): array
    {
        return $this->notAvailable('CloudInstance::getDiskUsage', 'GET service/{id}/vms/{vmid}/usage/disk', 'use the client area');
    }

    /**
     * List storage
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function listStorage(int $serviceId, int $vmId): array
    {
        return $this->notAvailable('CloudInstance::listStorage', 'GET service/{id}/vms/{vmid}/storage', 'use the client area');
    }

    /**
     * Resize storage
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function resizeStorage(int $serviceId, int $vmId, int $diskId, array $data): array
    {
        return $this->notAvailable('CloudInstance::resizeStorage', 'PUT service/{id}/vms/{vmid}/storage/{disk_id}', 'use the client area');
    }

    /**
     * List images
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function listImages(int $serviceId): array
    {
        return $this->notAvailable('CloudInstance::listImages', 'GET service/{id}/images', 'use the client area');
    }

    /**
     * Create image
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function createImage(int $serviceId, array $data): array
    {
        return $this->notAvailable('CloudInstance::createImage', 'POST service/{id}/images', 'use the client area');
    }

    /**
     * Get interface IPs
     */
    public function getInterfaceIps(int $serviceId, int $vmId, string $iface): array
    {
        return $this->http->get('/service/' . $serviceId . '/vms/' . $vmId . '/ips', ['iface' => $iface]);
    }

    /**
     * Delete IP
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function deleteIp(int $serviceId, int $vmId, int $ipId): array
    {
        return $this->notAvailable('CloudInstance::deleteIp', 'DELETE service/{id}/vms/{vmid}/ips/{ip_id}', 'IPs are listed with CloudInstance::listIps; add/remove them in the client area');
    }

    /**
     * Get rDNS
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getRdns(int $serviceId, int $vmId): array
    {
        return $this->notAvailable('CloudInstance::getRdns', 'GET service/{id}/vms/{vmid}/rdns', 'use NetworkServices::getRdns/setRdns (service/{id}/rdns)');
    }

    /**
     * Set rDNS
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function setRdns(int $serviceId, int $vmId, array $data): array
    {
        return $this->notAvailable('CloudInstance::setRdns', 'POST service/{id}/vms/{vmid}/rdns', 'use NetworkServices::getRdns/setRdns (service/{id}/rdns)');
    }

    /**
     * Rebuild network
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function rebuildNetwork(int $serviceId, int $vmId): array
    {
        return $this->notAvailable('CloudInstance::rebuildNetwork', 'POST service/{id}/vms/{vmid}/rebuild_network', 'use the client area');
    }

}
