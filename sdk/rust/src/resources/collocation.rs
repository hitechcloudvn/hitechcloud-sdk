// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Collocation Services: PDU port management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Collocation Services: PDU port management (`client.collocation`).
#[derive(Clone)]
pub struct CollocationResource {
    t: Arc<Transport>,
}

impl CollocationResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List PDU ports.
    ///
    /// `GET /service/{service_id}/pdu`
    pub async fn list_pdu(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pdu"),
                None,
                &[],
            )
            .await
    }

    /// Get PDU port.
    ///
    /// `GET /service/{service_id}/pdu/{port}`
    pub async fn get_pdu_port(&self, service_id: i64, port: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pdu/{port}"),
                None,
                &[],
            )
            .await
    }

    /// Set PDU port state.
    ///
    /// `POST /service/{service_id}/pdu/{port}`
    pub async fn set_pdu_port(
        &self,
        service_id: i64,
        port: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/pdu/{port}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
