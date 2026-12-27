// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Services: list, details, cancel, renew, billing cycle.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Services: list, details, cancel, renew, billing cycle (`client.services`).
#[derive(Clone)]
pub struct ServicesResource {
    t: Arc<Transport>,
}

impl ServicesResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List services.
    ///
    /// `GET /service`
    pub async fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/service", None, params).await
    }

    /// Get service.
    ///
    /// `GET /service/{service_id}`
    pub async fn get(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/service/{service_id}"), None, &[])
            .await
    }

    /// Get service methods.
    ///
    /// `GET /service/{service_id}/methods`
    pub async fn get_methods(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/methods"),
                None,
                &[],
            )
            .await
    }

    /// Cancel service.
    ///
    /// `POST /service/{service_id}/cancel`
    pub async fn cancel(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/cancel"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get service label.
    ///
    /// `GET /service/{service_id}/label`
    pub async fn get_label(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/label"),
                None,
                &[],
            )
            .await
    }

    /// Set service label.
    ///
    /// `POST /service/{service_id}/label`
    pub async fn set_label(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/label"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Renew service.
    ///
    /// `POST /service/{service_id}/renew`
    pub async fn renew(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/renew"),
                None,
                &[],
            )
            .await
    }

    /// Get service cycle.
    ///
    /// `GET /service/{service_id}/cycle`
    pub async fn get_cycle(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/cycle"),
                None,
                &[],
            )
            .await
    }

    /// Set service cycle.
    ///
    /// `POST /service/{service_id}/cycle`
    pub async fn set_cycle(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/cycle"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
