"""Billing & Contracts resource (6 endpoints)"""

from typing import Optional

from .base import BaseResource


class BillingResource(BaseResource):
    """Billing & Contracts: balance, invoices, payment methods"""

    def get_balance(self) -> dict:
        """GET /balance - Get account balance and credit"""
        return self._http.get("/balance")

    def list_invoices(self, page: Optional[int] = None, per_page: Optional[int] = None,
                      status: Optional[str] = None) -> dict:
        """GET /invoice - List all invoices"""
        params: dict = {}
        if page is not None:
            params["page"] = page
        if per_page is not None:
            params["per_page"] = per_page
        if status is not None:
            params["status"] = status
        return self._http.get("/invoice", params)

    def get_invoice(self, invoice_id: int) -> dict:
        """GET /invoice/{id} - Get invoice details"""
        return self._http.get(f"/invoice/{invoice_id}")

    def apply_credit(self, invoice_id: int) -> dict:
        """POST /invoice/{id}/credit - Apply account credit to invoice"""
        return self._http.post(f"/invoice/{invoice_id}/credit")

    def get_payment_methods(self) -> dict:
        """GET /payment - List available payment methods"""
        return self._http.get("/payment")

    def get_payment_fees(self) -> dict:
        """GET /payment/fees - List payment methods with fees"""
        return self._http.get("/payment/fees")
