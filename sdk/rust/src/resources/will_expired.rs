// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! WillExpired: expiring services and domains management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// WillExpired: expiring services and domains management (`client.will_expired`).
#[derive(Clone)]
pub struct WillExpiredResource {
    t: Arc<Transport>,
}

impl WillExpiredResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List expiring items.
    ///
    /// `GET /willexpired`
    pub async fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/willexpired", None, params).await
    }

    /// Get summary.
    ///
    /// `GET /willexpired/summary`
    pub async fn get_summary(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t
            .call(Method::GET, "/willexpired/summary", None, params)
            .await
    }

    /// Get config.
    ///
    /// `GET /willexpired/config`
    pub async fn get_config(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/willexpired/config", None, &[])
            .await
    }

    /// List invoices.
    ///
    /// `GET /willexpired/invoices`
    pub async fn list_invoices(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/willexpired/invoices", None, &[])
            .await
    }

    /// List requests.
    ///
    /// `GET /willexpired/requests`
    pub async fn list_requests(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/willexpired/requests", None, &[])
            .await
    }

    /// Export all.
    ///
    /// `GET /willexpired/export`
    pub async fn export_all(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/willexpired/export", None, &[])
            .await
    }

    /// Get item.
    ///
    /// `GET /willexpired/{item_type}/{item_id}`
    pub async fn get_item(&self, item_type: &str, item_id: i64) -> Result<Value> {
        let item_type = segment(item_type);
        self.t
            .call(
                Method::GET,
                &format!("/willexpired/{item_type}/{item_id}"),
                None,
                &[],
            )
            .await
    }

    /// Renew item.
    ///
    /// `POST /willexpired/{item_type}/{item_id}/renew`
    pub async fn renew(&self, item_type: &str, item_id: i64) -> Result<Value> {
        let item_type = segment(item_type);
        self.t
            .call(
                Method::POST,
                &format!("/willexpired/{item_type}/{item_id}/renew"),
                None,
                &[],
            )
            .await
    }

    /// Get auto-renew.
    ///
    /// `GET /willexpired/{item_type}/{item_id}/autorenew`
    pub async fn get_autorenew(&self, item_type: &str, item_id: i64) -> Result<Value> {
        let item_type = segment(item_type);
        self.t
            .call(
                Method::GET,
                &format!("/willexpired/{item_type}/{item_id}/autorenew"),
                None,
                &[],
            )
            .await
    }

    /// Set auto-renew.
    ///
    /// `PUT /willexpired/{item_type}/{item_id}/autorenew`
    pub async fn set_autorenew(
        &self,
        item_type: &str,
        item_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let item_type = segment(item_type);
        self.t
            .call(
                Method::PUT,
                &format!("/willexpired/{item_type}/{item_id}/autorenew"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
