"""Notifications resource (3 endpoints)"""

from typing import Optional

from .base import BaseResource


class NotificationsResource(BaseResource):
    """Notifications: manage notification preferences"""

    def list(self, page: Optional[int] = None, per_page: Optional[int] = None) -> dict:
        """GET /notifications - List all notifications"""
        params = {}
        if page is not None:
            params["page"] = page
        if per_page is not None:
            params["per_page"] = per_page
        return self._http.get("/notifications", params)

    def list_new(self) -> dict:
        """GET /notifications/new - Return only new portal notifications"""
        return self._http.get("/notifications/new")

    def acknowledge(self, notification_id: int) -> dict:
        """PUT /notifications/{id}/ack - Mark notification as read"""
        return self._http.put(f"/notifications/{notification_id}/ack")
