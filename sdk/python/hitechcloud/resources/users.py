"""User Profile resource (3 endpoints)"""

from typing import Optional

from .base import BaseResource


class UsersResource(BaseResource):
    """User Profile: view/update account details, logs"""

    def get_details(self) -> dict:
        """GET /details - Return registration details for my account"""
        return self._http.get("/details")

    def update_details(self, **kwargs) -> dict:
        """PUT /details - Update registration details"""
        return self._http.put("/details", kwargs)

    def get_logs(self, page: Optional[int] = None, per_page: Optional[int] = None) -> dict:
        """GET /logs - Returns logs from history"""
        params = {}
        if page is not None:
            params["page"] = page
        if per_page is not None:
            params["per_page"] = per_page
        return self._http.get("/logs", params)
