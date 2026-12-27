// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Affiliate: affiliate program management.

use std::sync::Arc;

use reqwest::Method;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Affiliate: affiliate program management (`client.affiliate`).
#[derive(Clone)]
pub struct AffiliateResource {
    t: Arc<Transport>,
}

impl AffiliateResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get affiliate summary.
    ///
    /// `GET /affiliates/summary`
    pub async fn get_summary(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/affiliates/summary", None, &[])
            .await
    }

    /// List campaigns.
    ///
    /// `GET /affiliates/campaigns`
    pub async fn list_campaigns(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/affiliates/campaigns", None, &[])
            .await
    }

    /// List commissions.
    ///
    /// `GET /affiliates/commissions`
    pub async fn list_commissions(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t
            .call(Method::GET, "/affiliates/commissions", None, params)
            .await
    }

    /// List payouts.
    ///
    /// `GET /affiliates/payouts`
    pub async fn list_payouts(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/affiliates/payouts", None, &[])
            .await
    }

    /// List vouchers.
    ///
    /// `GET /affiliates/vouchers`
    pub async fn list_vouchers(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/affiliates/vouchers", None, &[])
            .await
    }

    /// List commission plans.
    ///
    /// `GET /affiliates/commissionplans`
    pub async fn list_commission_plans(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/affiliates/commissionplans", None, &[])
            .await
    }
}
