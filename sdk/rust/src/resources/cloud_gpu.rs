// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Cloud GPU: GPU instance management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Cloud GPU: GPU instance management (`client.cloud_gpu`).
#[derive(Clone)]
pub struct CloudGpuResource {
    t: Arc<Transport>,
}

impl CloudGpuResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Reboot VM.
    ///
    /// `PUT /service/{service_id}/vms/reboot`
    pub async fn reboot(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/service/{service_id}/vms/reboot"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Stop VM.
    ///
    /// `PUT /service/{service_id}/vms/stop`
    pub async fn stop(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/service/{service_id}/vms/stop"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Start VM.
    ///
    /// `PUT /service/{service_id}/vms/start`
    pub async fn start(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/service/{service_id}/vms/start"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get firewall rules.
    ///
    /// `GET /service/{service_id}/vms/firewall`
    pub async fn get_firewall(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/firewall"),
                None,
                &[],
            )
            .await
    }

    /// Create firewall rule.
    ///
    /// `POST /service/{service_id}/vms/firewall`
    pub async fn create_firewall_rule(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/firewall"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete firewall rule.
    ///
    /// `DELETE /service/{service_id}/vms/firewall/{position}`
    pub async fn delete_firewall_rule(&self, service_id: i64, position: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/vms/firewall/{position}"),
                None,
                &[],
            )
            .await
    }
}
