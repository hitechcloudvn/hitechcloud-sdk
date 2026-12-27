// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! AffiliatesAdvanced: advanced affiliate management with client_id.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// AffiliatesAdvanced: advanced affiliate management with client_id (`client.affiliates_advanced`).
#[derive(Clone)]
pub struct AffiliatesAdvancedResource {
    t: Arc<Transport>,
}

impl AffiliatesAdvancedResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get affiliate info.
    ///
    /// `GET /affiliates_adv/{client_id}/info`
    pub async fn get_info(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/info"),
                None,
                &[],
            )
            .await
    }

    /// Get stats.
    ///
    /// `GET /affiliates_adv/{client_id}/stats`
    pub async fn get_stats(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/stats"),
                None,
                &[],
            )
            .await
    }

    /// Get commission plans.
    ///
    /// `GET /affiliates_adv/{client_id}/commission-plans`
    pub async fn get_commission_plans(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/commission-plans"),
                None,
                &[],
            )
            .await
    }

    /// Get vouchers.
    ///
    /// `GET /affiliates_adv/{client_id}/vouchers`
    pub async fn get_vouchers(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/vouchers"),
                None,
                &[],
            )
            .await
    }

    /// Get commissions.
    ///
    /// `GET /affiliates_adv/{client_id}/commissions`
    pub async fn get_commissions(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/commissions"),
                None,
                &[],
            )
            .await
    }

    /// Get referrals.
    ///
    /// `GET /affiliates_adv/{client_id}/referrals`
    pub async fn get_referrals(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/referrals"),
                None,
                &[],
            )
            .await
    }

    /// Get payouts.
    ///
    /// `GET /affiliates_adv/{client_id}/payouts`
    pub async fn get_payouts(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/payouts"),
                None,
                &[],
            )
            .await
    }

    /// Get campaigns.
    ///
    /// `GET /affiliates_adv/{client_id}/campaigns`
    pub async fn get_campaigns(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/campaigns"),
                None,
                &[],
            )
            .await
    }

    /// Get audit log.
    ///
    /// `GET /affiliates_adv/{client_id}/audit`
    pub async fn get_audit(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/affiliates_adv/{client_id}/audit"),
                None,
                &[],
            )
            .await
    }

    /// Activate affiliate.
    ///
    /// `POST /affiliates_adv/{client_id}/activate`
    pub async fn activate(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/affiliates_adv/{client_id}/activate"),
                None,
                &[],
            )
            .await
    }

    /// Set commission plan.
    ///
    /// `POST /affiliates_adv/{client_id}/commission-plan/{commission_id}`
    pub async fn set_commission_plan(&self, client_id: i64, commission_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/affiliates_adv/{client_id}/commission-plan/{commission_id}"),
                None,
                &[],
            )
            .await
    }

    /// Generate voucher.
    ///
    /// `POST /affiliates_adv/{client_id}/vouchers/{plan_id}`
    pub async fn generate_voucher(&self, client_id: i64, plan_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/affiliates_adv/{client_id}/vouchers/{plan_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete voucher.
    ///
    /// `DELETE /affiliates_adv/{client_id}/vouchers/{voucher_id}`
    pub async fn delete_voucher(&self, client_id: i64, voucher_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/affiliates_adv/{client_id}/vouchers/{voucher_id}"),
                None,
                &[],
            )
            .await
    }

    /// Set landing page.
    ///
    /// `POST /affiliates_adv/{client_id}/landing-page`
    pub async fn set_landing_page(
        &self,
        client_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/affiliates_adv/{client_id}/landing-page"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
