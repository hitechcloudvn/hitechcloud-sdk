// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! vCloudStack Public Cloud: rescue, unrescue, console, usage.

use std::sync::Arc;

use reqwest::Method;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// vCloudStack Public Cloud: rescue, unrescue, console, usage (`client.vcloudstack`).
#[derive(Clone)]
pub struct VCloudStackResource {
    t: Arc<Transport>,
}

impl VCloudStackResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Rescue VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/rescue`
    pub async fn rescue(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/rescue"),
                None,
                &[],
            )
            .await
    }

    /// Unrescue VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/unrescue`
    pub async fn unrescue(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/unrescue"),
                None,
                &[],
            )
            .await
    }

    /// Get console URL.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/console`
    pub async fn get_console(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/console"),
                None,
                &[],
            )
            .await
    }

    /// Get VM usage.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/usage`
    pub async fn get_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/usage"),
                None,
                &[],
            )
            .await
    }
}
