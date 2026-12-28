"""Proxmox Backup resource (9 endpoints)"""

from .base import BaseResource


class ProxmoxBackupResource(BaseResource):
    """Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token"""

    def get_connection_info(self, service_id: int) -> dict:
        """Deprecated: GET service/{id}/pbs is not in the User API; raises EndpointNotAvailableError.

        Get backup connection info
        """
        self._not_available("ProxmoxBackup.get_connection_info", "GET service/{id}/pbs", "use the client area")

    def get_credentials(self, service_id: int) -> dict:
        """Deprecated: GET service/{id}/pbs/credentials is not in the User API; raises EndpointNotAvailableError.

        Get backup credentials
        """
        self._not_available("ProxmoxBackup.get_credentials", "GET service/{id}/pbs/credentials", "use the client area")

    def get_usage(self, service_id: int) -> dict:
        """Deprecated: GET service/{id}/pbs/usage is not in the User API; raises EndpointNotAvailableError.

        Get backup usage
        """
        self._not_available("ProxmoxBackup.get_usage", "GET service/{id}/pbs/usage", "use the client area")

    def get_metrics(self, service_id: int) -> dict:
        """Deprecated: GET service/{id}/pbs/metrics is not in the User API; raises EndpointNotAvailableError.

        Get backup metrics
        """
        self._not_available("ProxmoxBackup.get_metrics", "GET service/{id}/pbs/metrics", "use the client area")

    def list_snapshots(self, service_id: int) -> dict:
        """Deprecated: GET service/{id}/pbs/snapshots is not in the User API; raises EndpointNotAvailableError.

        List snapshots
        """
        self._not_available("ProxmoxBackup.list_snapshots", "GET service/{id}/pbs/snapshots", "use the client area")

    def list_groups(self, service_id: int) -> dict:
        """Deprecated: GET service/{id}/pbs/groups is not in the User API; raises EndpointNotAvailableError.

        List backup groups
        """
        self._not_available("ProxmoxBackup.list_groups", "GET service/{id}/pbs/groups", "use the client area")

    def change_password(self, service_id: int, password: str) -> dict:
        """Deprecated: POST service/{id}/pbs/password is not in the User API; raises EndpointNotAvailableError.

        Change backup password
        """
        self._not_available("ProxmoxBackup.change_password", "POST service/{id}/pbs/password", "use the client area")

    def rotate_token(self, service_id: int) -> dict:
        """Deprecated: POST service/{id}/pbs/token is not in the User API; raises EndpointNotAvailableError.

        Rotate API token
        """
        self._not_available("ProxmoxBackup.rotate_token", "POST service/{id}/pbs/token", "use the client area")

    def revoke_token(self, service_id: int) -> dict:
        """Deprecated: DELETE service/{id}/pbs/token is not in the User API; raises EndpointNotAvailableError.

        Revoke API token
        """
        self._not_available("ProxmoxBackup.revoke_token", "DELETE service/{id}/pbs/token", "use the client area")
