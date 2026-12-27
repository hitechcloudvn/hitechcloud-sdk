// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! SSL Certificates: list, order, download certificates.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// SSL Certificates: list, order, download certificates (`client.ssl`).
#[derive(Clone)]
pub struct SslResource {
    t: Arc<Transport>,
}

impl SslResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List certificates.
    ///
    /// `GET /certificate`
    pub async fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/certificate", None, params).await
    }

    /// Get certificate.
    ///
    /// `GET /certificate/{cert_id}`
    pub async fn get(&self, cert_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/certificate/{cert_id}"), None, &[])
            .await
    }

    /// Get certificate CRT.
    ///
    /// `GET /certificate/{cert_id}/crt`
    pub async fn get_crt(&self, cert_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/certificate/{cert_id}/crt"),
                None,
                &[],
            )
            .await
    }

    /// List SSL orders.
    ///
    /// `GET /certificate/order`
    pub async fn list_orders(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t
            .call(Method::GET, "/certificate/order", None, params)
            .await
    }

    /// Create SSL order.
    ///
    /// `POST /certificate/order`
    pub async fn create_order(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/certificate/order",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get order software.
    ///
    /// `GET /certificate/order/{product_id}/software`
    pub async fn get_order_software(&self, product_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/certificate/order/{product_id}/software"),
                None,
                &[],
            )
            .await
    }
}
