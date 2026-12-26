"""SSL Certificates resource (6 endpoints)"""

from typing import Optional

from .base import BaseResource


class SSLResource(BaseResource):
    """SSL Certificates: list, order, download certificates"""

    def list(self, page: Optional[int] = None, per_page: Optional[int] = None) -> dict:
        """GET /certificate - List all SSL certificates"""
        params = {}
        if page is not None:
            params["page"] = page
        if per_page is not None:
            params["per_page"] = per_page
        return self._http.get("/certificate", params)

    def get(self, certificate_id: int) -> dict:
        """GET /certificate/{id} - Return certificate details"""
        return self._http.get(f"/certificate/{certificate_id}")

    def download(self, certificate_id: int) -> dict:
        """GET /certificate/{id}/crt - Download X.509 certificate"""
        return self._http.get(f"/certificate/{certificate_id}/crt")

    def list_available(self) -> dict:
        """GET /certificate/order - List available certificates for purchase"""
        return self._http.get("/certificate/order")

    def order(self, product_id: int, csr: str, server_software_id: Optional[int] = None) -> dict:
        """POST /certificate/order - Order new certificate"""
        data = {
            "product_id": product_id,
            "csr": csr,
        }
        if server_software_id is not None:
            data["server_software_id"] = server_software_id
        return self._http.post("/certificate/order", data)

    def list_server_software(self, product_id: int) -> dict:
        """GET /certificate/order/{product_id}/software - List server software"""
        return self._http.get(f"/certificate/order/{product_id}/software")
