// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates (`client.partner`).
#[derive(Clone)]
pub struct PartnerResource {
    t: Arc<Transport>,
}

impl PartnerResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get partner info.
    ///
    /// `GET /partner`
    pub async fn get_partner_info(&self) -> Result<Value> {
        self.t.call(Method::GET, "/partner", None, &[]).await
    }

    /// Apply.
    ///
    /// `POST /partner/apply`
    pub async fn apply(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/partner/apply",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List tiers.
    ///
    /// `GET /partner/tiers`
    pub async fn list_tiers(&self) -> Result<Value> {
        self.t.call(Method::GET, "/partner/tiers", None, &[]).await
    }

    /// Get pricing.
    ///
    /// `GET /partner/pricing`
    pub async fn get_pricing(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/partner/pricing", None, &[])
            .await
    }

    /// List customers.
    ///
    /// `GET /partner/customers`
    pub async fn list_customers(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/partner/customers", None, &[])
            .await
    }

    /// Get earnings.
    ///
    /// `GET /partner/earnings`
    pub async fn get_earnings(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/partner/earnings", None, &[])
            .await
    }

    /// Get wallet.
    ///
    /// `GET /partner/wallet`
    pub async fn get_wallet(&self) -> Result<Value> {
        self.t.call(Method::GET, "/partner/wallet", None, &[]).await
    }

    /// List payouts.
    ///
    /// `GET /partner/payouts`
    pub async fn list_payouts(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/partner/payouts", None, &[])
            .await
    }

    /// Request payout.
    ///
    /// `POST /partner/payouts`
    pub async fn request_payout(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/partner/payouts",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List leads.
    ///
    /// `GET /partner/leads`
    pub async fn list_leads(&self) -> Result<Value> {
        self.t.call(Method::GET, "/partner/leads", None, &[]).await
    }

    /// Create lead.
    ///
    /// `POST /partner/leads`
    pub async fn create_lead(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/partner/leads",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get referral.
    ///
    /// `GET /partner/referral`
    pub async fn get_referral(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/partner/referral", None, &[])
            .await
    }

    /// Get rates.
    ///
    /// `GET /partner/rates`
    pub async fn get_rates(&self) -> Result<Value> {
        self.t.call(Method::GET, "/partner/rates", None, &[]).await
    }
}
