"""Affiliate resource (6 endpoints)"""

from .base import BaseResource


class AffiliateResource(BaseResource):
    """Affiliate: affiliate program management"""

    def get_summary(self) -> dict:
        """GET /affiliates/summary - Get Affiliate summary"""
        return self._http.get("/affiliates/summary")

    def list_campaigns(self) -> dict:
        """GET /affiliates/campaigns - Get Affiliate campaigns"""
        return self._http.get("/affiliates/campaigns")

    def list_commissions(self) -> dict:
        """GET /affiliates/commissions - Get Affiliate commissions"""
        return self._http.get("/affiliates/commissions")

    def list_payouts(self) -> dict:
        """GET /affiliates/payouts - Get Affiliate payouts"""
        return self._http.get("/affiliates/payouts")

    def list_vouchers(self) -> dict:
        """GET /affiliates/vouchers - Get Affiliate vouchers"""
        return self._http.get("/affiliates/vouchers")

    def list_commission_plans(self) -> dict:
        """GET /affiliates/commissionplans - Get Affiliate commission plans"""
        return self._http.get("/affiliates/commissionplans")
