// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Hosting Services: reinstall, status, bandwidth, reset.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Hosting Services: reinstall, status, bandwidth, reset (`client.hosting`).
#[derive(Clone)]
pub struct HostingResource {
    t: Arc<Transport>,
}

impl HostingResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get reinstall info.
    ///
    /// `GET /service/{service_id}/reinstall`
    pub async fn get_reinstall(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/reinstall"),
                None,
                &[],
            )
            .await
    }

    /// Reinstall.
    ///
    /// `POST /service/{service_id}/reinstall`
    pub async fn reinstall(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/reinstall"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get status.
    ///
    /// `GET /service/{service_id}/status`
    pub async fn get_status(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/status"),
                None,
                &[],
            )
            .await
    }

    /// Get bandwidth graphs.
    ///
    /// `GET /service/{service_id}/bandwidth-graphs`
    pub async fn get_bandwidth_graphs(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/bandwidth-graphs"),
                None,
                &[],
            )
            .await
    }

    /// Get bandwidth.
    ///
    /// `GET /service/{service_id}/bandwidth`
    pub async fn get_bandwidth(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/bandwidth"),
                None,
                &[],
            )
            .await
    }

    /// Reset password.
    ///
    /// `POST /service/{service_id}/reset`
    pub async fn reset_password(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/reset"),
                None,
                &[],
            )
            .await
    }
}
