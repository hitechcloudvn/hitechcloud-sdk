"""Cart resource (6 endpoints)"""

from .base import BaseResource


class CartResource(BaseResource):
    """Cart: shopping cart management"""

    def list_categories(self) -> dict:
        """GET /category - Return a list of product categories"""
        return self._http.get("/category")

    def list_products(self, category_id: int) -> dict:
        """GET /category/{category_id}/product - List products in category"""
        return self._http.get(f"/category/{category_id}/product")

    def get_product_config(self, product_id: int) -> dict:
        """GET /order/{product_id} - Get product configuration details"""
        return self._http.get(f"/order/{product_id}")

    def order_product(self, product_id: int, **kwargs) -> dict:
        """POST /order/{product_id} - Order new service"""
        return self._http.post(f"/order/{product_id}", kwargs)

    def order_multiple(self, items: list, **kwargs) -> dict:
        """POST /order - Order multiple services"""
        data = {"items": items, **kwargs}
        return self._http.post("/order", data)

    def get_quote(self, items: list, **kwargs) -> dict:
        """POST /quote - Calculate order cost and recurring prices"""
        data = {"items": items, **kwargs}
        return self._http.post("/quote", data)
