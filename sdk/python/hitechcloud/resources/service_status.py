"""Service Status resource (2 endpoints)"""

from .base import BaseResource


class ServiceStatusResource(BaseResource):
    """Service Status: list and manage service statuses"""

    def list(self) -> dict:
        """GET /statuses - Returns a list of all statuses"""
        return self._http.get("/statuses")

    def get(self, status_id: int) -> dict:
        """PUT /statuses/{id} - Returns details of status"""
        return self._http.put(f"/statuses/{status_id}")
