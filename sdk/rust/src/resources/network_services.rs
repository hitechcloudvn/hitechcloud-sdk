// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Network Services: IP addresses and reverse DNS for services.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Network Services: IP addresses and reverse DNS for services (`client.network_services`).
#[derive(Clone)]
pub struct NetworkServicesResource {
    t: Arc<Transport>,
}

impl NetworkServicesResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get IPs.
    ///
    /// `GET /service/{service_id}/ip`
    pub async fn get_ips(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/service/{service_id}/ip"), None, &[])
            .await
    }

    /// Get rDNS.
    ///
    /// `GET /service/{service_id}/rdns`
    pub async fn get_rdns(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/rdns"),
                None,
                &[],
            )
            .await
    }

    /// Set rDNS.
    ///
    /// `POST /service/{service_id}/rdns`
    pub async fn set_rdns(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/rdns"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
