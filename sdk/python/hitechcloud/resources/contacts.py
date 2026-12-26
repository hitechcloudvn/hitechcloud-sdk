"""Contacts resource (5 endpoints)"""

from typing import Optional

from .base import BaseResource


class ContactsResource(BaseResource):
    """Contacts: manage account contacts"""

    def list(self, page: Optional[int] = None, per_page: Optional[int] = None) -> dict:
        """GET /contact - Return a list of contacts on this account"""
        params = {}
        if page is not None:
            params["page"] = page
        if per_page is not None:
            params["per_page"] = per_page
        return self._http.get("/contact", params)

    def create(self, **kwargs) -> dict:
        """POST /contact - Create new contact account"""
        return self._http.post("/contact", kwargs)

    def get_privileges(self) -> dict:
        """GET /contact/privileges - List possible contact privileges"""
        return self._http.get("/contact/privileges")

    def get(self, contact_id: int) -> dict:
        """GET /contact/{id} - Get contact details"""
        return self._http.get(f"/contact/{contact_id}")

    def update(self, contact_id: int, **kwargs) -> dict:
        """PUT /contact/{id} - Update contact details"""
        return self._http.put(f"/contact/{contact_id}", kwargs)
