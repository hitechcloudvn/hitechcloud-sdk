"""Services resource (9 endpoints)"""

from typing import Optional

from .base import BaseResource


class ServicesResource(BaseResource):
    """Services: list, details, cancel, renew, billing cycle"""

    def list(self, page: Optional[int] = None, per_page: Optional[int] = None, status: Optional[str] = None) -> dict:
        """GET /service - List all services"""
        params: dict = {}
        if page is not None:
            params["page"] = page
        if per_page is not None:
            params["per_page"] = per_page
        if status is not None:
            params["status"] = status
        return self._http.get("/service", params)

    def get(self, service_id: int) -> dict:
        """GET /service/{id} - Return service details"""
        return self._http.get(f"/service/{service_id}")

    def list_methods(self, service_id: int) -> dict:
        """GET /service/{id}/methods - List methods available for service"""
        return self._http.get(f"/service/{service_id}/methods")

    def cancel(self, service_id: int, reason: Optional[str] = None) -> dict:
        """POST /service/{id}/cancel - Request service cancellation"""
        data = {}
        if reason:
            data["reason"] = reason
        return self._http.post(f"/service/{service_id}/cancel", data)

    def get_label(self, service_id: int) -> dict:
        """GET /service/{id}/label - Show current service label"""
        return self._http.get(f"/service/{service_id}/label")

    def set_label(self, service_id: int, label: str) -> dict:
        """POST /service/{id}/label - Set new custom label"""
        return self._http.post(f"/service/{service_id}/label", {"label": label})

    def renew(self, service_id: int) -> dict:
        """POST /service/{id}/renew - Generate renewal invoice"""
        return self._http.post(f"/service/{service_id}/renew")

    def list_billing_cycles(self, service_id: int) -> dict:
        """GET /service/{id}/cycle - Get billing cycle options"""
        return self._http.get(f"/service/{service_id}/cycle")

    def change_billing_cycle(self, service_id: int, cycle_id: int) -> dict:
        """POST /service/{id}/cycle - Change billing cycle"""
        return self._http.post(f"/service/{service_id}/cycle", {"cycle_id": cycle_id})
