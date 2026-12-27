// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Billing & Contracts: balance, invoices, payment methods.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Billing & Contracts: balance, invoices, payment methods (`client.billing`).
#[derive(Clone)]
pub struct BillingResource {
    t: Arc<Transport>,
}

impl BillingResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get balance.
    ///
    /// `GET /balance`
    pub async fn get_balance(&self) -> Result<Value> {
        self.t.call(Method::GET, "/balance", None, &[]).await
    }

    /// List invoices.
    ///
    /// `GET /invoice`
    pub async fn list_invoices(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/invoice", None, params).await
    }

    /// Get invoice.
    ///
    /// `GET /invoice/{invoice_id}`
    pub async fn get_invoice(&self, invoice_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/invoice/{invoice_id}"), None, &[])
            .await
    }

    /// Apply credit.
    ///
    /// `POST /invoice/{invoice_id}/credit`
    pub async fn apply_credit(
        &self,
        invoice_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/invoice/{invoice_id}/credit"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List payments.
    ///
    /// `GET /payment`
    pub async fn list_payments(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/payment", None, params).await
    }

    /// Get payment fees.
    ///
    /// `GET /payment/fees`
    pub async fn get_payment_fees(&self) -> Result<Value> {
        self.t.call(Method::GET, "/payment/fees", None, &[]).await
    }
}
