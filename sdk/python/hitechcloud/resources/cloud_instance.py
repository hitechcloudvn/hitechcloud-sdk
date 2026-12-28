"""Cloud Instance resource (25 endpoints)"""

from .base import BaseResource


class CloudInstanceResource(BaseResource):
    """Cloud Instance: full VM lifecycle management"""

    def list_vms(self, service_id: int) -> dict:
        """GET /service/{id}/vms - List virtual servers"""
        return self._http.get(f"/service/{service_id}/vms")

    def create_vm(self, service_id: int, **kwargs) -> dict:
        """POST /service/{id}/vms - Create new virtual server"""
        return self._http.post(f"/service/{service_id}/vms", kwargs)

    def get_vm(self, service_id: int, vmid: int) -> dict:
        """GET /service/{id}/vms/{vmid} - Get VM details"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}")

    def destroy_vm(self, service_id: int, vmid: int) -> dict:
        """DELETE /service/{id}/vms/{vmid} - Remove virtual server"""
        return self._http.delete(f"/service/{service_id}/vms/{vmid}")

    def resize_vm(self, service_id: int, vmid: int, **kwargs) -> dict:
        """PUT /service/{id}/vms/{vmid} - Edit/resize virtual server"""
        return self._http.put(f"/service/{service_id}/vms/{vmid}", kwargs)

    def stop_vm(self, service_id: int, vmid: int) -> dict:
        """POST /service/{id}/vms/{vmid}/stop - Stop virtual server"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/stop")

    def start_vm(self, service_id: int, vmid: int) -> dict:
        """POST /service/{id}/vms/{vmid}/start - Start virtual server"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/start")

    def reboot_vm(self, service_id: int, vmid: int, **kwargs) -> dict:
        """POST /service/{id}/vms/{vmid}/reboot - Reboot virtual server"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/reboot", kwargs)

    def reset_password(self, service_id: int, vmid: int) -> dict:
        """POST /service/{id}/vms/{vmid}/resetpwd - Reset root password"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/resetpwd")

    def rebuild_vm(self, service_id: int, vmid: int, **kwargs) -> dict:
        """POST /service/{id}/vms/{vmid}/rebuild - Rebuild server"""
        return self._http.post(f"/service/{service_id}/vms/{vmid}/rebuild", kwargs)

    def list_vm_ips(self, service_id: int, vmid: int) -> dict:
        """GET /service/{id}/vms/{vmid}/ips - List IPs assigned to VM"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}/ips")

    def assign_ip(self, service_id: int, vmid: int, **kwargs) -> dict:
        """Deprecated: POST service/{id}/vms/{vmid}/ips is not in the User API; raises EndpointNotAvailableError.

        Assign IP to VM
        """
        self._not_available(
            "CloudInstance.assign_ip",
            "POST service/{id}/vms/{vmid}/ips",
            "IPs are listed with cloud_instance.list_vm_ips; add/remove them in the client area",
        )

    def list_interfaces(self, service_id: int, vmid: int) -> dict:
        """GET /service/{id}/vms/{vmid}/interfaces - List network interfaces"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}/interfaces")

    def get_cpu_usage(self, service_id: int, vmid: int) -> dict:
        """GET /service/{id}/vms/{vmid}/usage/cpu - CPU usage graph"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}/usage/cpu")

    def get_network_usage(self, service_id: int, vmid: int) -> dict:
        """GET /service/{id}/vms/{vmid}/usage/net - Network usage graph"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}/usage/net")

    def get_disk_usage(self, service_id: int, vmid: int) -> dict:
        """Deprecated: GET service/{id}/vms/{vmid}/usage/disk is not in the User API; raises EndpointNotAvailableError.

        Disk usage graph
        """
        self._not_available("CloudInstance.get_disk_usage", "GET service/{id}/vms/{vmid}/usage/disk", "use the client area")

    def list_disks(self, service_id: int, vmid: int) -> dict:
        """Deprecated: GET service/{id}/vms/{vmid}/storage is not in the User API; raises EndpointNotAvailableError.

        List disks attached to VM
        """
        self._not_available("CloudInstance.list_disks", "GET service/{id}/vms/{vmid}/storage", "use the client area")

    def resize_disk(self, service_id: int, vmid: int, diskid: int, **kwargs) -> dict:
        """Deprecated: PUT service/{id}/vms/{vmid}/storage/{diskid} is not in the User API; raises EndpointNotAvailableError.

        Resize disk
        """
        self._not_available("CloudInstance.resize_disk", "PUT service/{id}/vms/{vmid}/storage/{diskid}", "use the client area")

    def list_iso_images(self, service_id: int) -> dict:
        """Deprecated: GET service/{id}/images is not in the User API; raises EndpointNotAvailableError.

        List ISO images
        """
        self._not_available("CloudInstance.list_iso_images", "GET service/{id}/images", "use the client area")

    def add_iso_image(self, service_id: int, **kwargs) -> dict:
        """Deprecated: POST service/{id}/images is not in the User API; raises EndpointNotAvailableError.

        Add ISO image
        """
        self._not_available("CloudInstance.add_iso_image", "POST service/{id}/images", "use the client area")

    def list_available_ips(self, service_id: int, vmid: int, iface: str) -> dict:
        """GET /service/{id}/vms/{vmid}/ips?iface={iface} - List the IPs of one interface"""
        return self._http.get(f"/service/{service_id}/vms/{vmid}/ips", {"iface": iface})

    def remove_ip(self, service_id: int, vmid: int, ipid: int) -> dict:
        """Deprecated: DELETE service/{id}/vms/{vmid}/ips/{ipid} is not in the User API; raises EndpointNotAvailableError.

        Remove IP from VM
        """
        self._not_available(
            "CloudInstance.remove_ip",
            "DELETE service/{id}/vms/{vmid}/ips/{ipid}",
            "IPs are listed with cloud_instance.list_vm_ips; add/remove them in the client area",
        )

    def get_rdns(self, service_id: int, vmid: int) -> dict:
        """Deprecated: GET service/{id}/vms/{vmid}/rdns is not in the User API; raises EndpointNotAvailableError.

        Get reverse DNS entries
        """
        self._not_available(
            "CloudInstance.get_rdns",
            "GET service/{id}/vms/{vmid}/rdns",
            "use network_services.get_rdns/update_rdns (service/{id}/rdns)",
        )

    def update_rdns(self, service_id: int, vmid: int, **kwargs) -> dict:
        """Deprecated: POST service/{id}/vms/{vmid}/rdns is not in the User API; raises EndpointNotAvailableError.

        Update reverse DNS entries
        """
        self._not_available(
            "CloudInstance.update_rdns",
            "POST service/{id}/vms/{vmid}/rdns",
            "use network_services.get_rdns/update_rdns (service/{id}/rdns)",
        )

    def rebuild_network(self, service_id: int, vmid: int) -> dict:
        """Deprecated: POST service/{id}/vms/{vmid}/rebuild_network is not in the User API; raises EndpointNotAvailableError.

        Rebuild network
        """
        self._not_available("CloudInstance.rebuild_network", "POST service/{id}/vms/{vmid}/rebuild_network", "use the client area")
