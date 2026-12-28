"""Cloud Service resource (10 endpoints)"""

from .base import BaseResource


class CloudServiceResource(BaseResource):
    """Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces"""

    def shutdown_vm(self, service_id: int, vmid: int) -> dict:
        """POST /service/{id}/vms/{vmid}/shutdown - Perform graceful shutdown"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/shutdown")

    def reset_vm(self, service_id: int, vmid: int) -> dict:
        """POST /service/{id}/vms/{vmid}/reset - Reset virtual server power"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/reset")

    def change_hostname(self, service_id: int, vmid: int, hostname: str) -> dict:
        """Deprecated: POST service/{id}/vms/{vmid}/hostname is not in the User API; raises EndpointNotAvailableError.

        Update VM hostname
        """
        self._not_available(
            "CloudService.change_hostname",
            "POST service/{id}/vms/{vmid}/hostname",
            "use bare_metal.update_hostname (service/{id}/hostname)",
        )

    def list_ip_pools(self, service_id: int, vmid: int) -> dict:
        """GET /service/{id}/vms/{vmid}/ippool - List IP pools"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}/ippool")

    def allocate_ip(self, service_id: int, vmid: int, pool: str) -> dict:
        """POST /service/{id}/vms/{vmid}/ippool/{pool} - Allocate new IP"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/ippool/{pool}")

    def list_networks(self, service_id: int) -> dict:
        """GET /service/{id}/networks - List available networks"""
        return self._http.get(f"/service/{service_id}/networks")

    def add_interface(self, service_id: int, vmid: int, **kwargs) -> dict:
        """POST /service/{id}/vms/{vmid}/interfaces - Add network interface"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/interfaces", kwargs)

    def get_interface(self, service_id: int, vmid: int, iface: str) -> dict:
        """GET /service/{id}/vms/{vmid}/interfaces/{iface} - Get interface details"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}/interfaces/{iface}")

    def update_interface(self, service_id: int, vmid: int, iface: str, **kwargs) -> dict:
        """PUT /service/{id}/vms/{vmid}/interfaces/{iface} - Update interface"""
        return self._http.put(f"/service/{service_id}/vms/{vmid}/interfaces/{iface}", kwargs)

    def remove_interface(self, service_id: int, vmid: int, iface: str) -> dict:
        """DELETE /service/{id}/vms/{vmid}/interfaces/{iface} - Remove interface"""
        return self._http.delete(f"/service/{service_id}/vms/{vmid}/interfaces/{iface}")
