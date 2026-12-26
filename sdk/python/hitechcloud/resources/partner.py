"""Partner resource (13 endpoints)"""

from .base import BaseResource


class PartnerResource(BaseResource):
    """Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates"""

    def get_partner_info(self) -> dict:
        """GET /partner - Get partner info"""
        return self._http.get("/partner")

    def apply(self, **kwargs) -> dict:
        """POST /partner/apply - Apply to partner program"""
        return self._http.post("/partner/apply", kwargs)

    def list_tiers(self) -> dict:
        """GET /partner/tiers - List partner tiers"""
        return self._http.get("/partner/tiers")

    def get_pricing(self) -> dict:
        """GET /partner/pricing - Get partner pricing"""
        return self._http.get("/partner/pricing")

    def list_customers(self) -> dict:
        """GET /partner/customers - List customers"""
        return self._http.get("/partner/customers")

    def get_earnings(self) -> dict:
        """GET /partner/earnings - Get earnings"""
        return self._http.get("/partner/earnings")

    def get_wallet(self) -> dict:
        """GET /partner/wallet - Get wallet balance"""
        return self._http.get("/partner/wallet")

    def list_payouts(self) -> dict:
        """GET /partner/payouts - List payouts"""
        return self._http.get("/partner/payouts")

    def request_payout(self, **kwargs) -> dict:
        """POST /partner/payouts - Request payout"""
        return self._http.post("/partner/payouts", kwargs)

    def list_leads(self) -> dict:
        """GET /partner/leads - List leads"""
        return self._http.get("/partner/leads")

    def create_lead(self, **kwargs) -> dict:
        """POST /partner/leads - Create lead"""
        return self._http.post("/partner/leads", kwargs)

    def get_referral(self) -> dict:
        """GET /partner/referral - Get referral info"""
        return self._http.get("/partner/referral")

    def get_rates(self) -> dict:
        """GET /partner/rates - Get exchange rates"""
        return self._http.get("/partner/rates")
