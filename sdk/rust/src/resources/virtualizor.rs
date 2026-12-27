// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Virtualizor: VPS management via Virtualizor panel.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Virtualizor: VPS management via Virtualizor panel (`client.virtualizor`).
#[derive(Clone)]
pub struct VirtualizorResource {
    t: Arc<Transport>,
}

impl VirtualizorResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Suspend VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/suspend`
    pub async fn suspend(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/suspend"),
                None,
                &[],
            )
            .await
    }

    /// Unsuspend VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/unsuspend`
    pub async fn unsuspend(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/unsuspend"),
                None,
                &[],
            )
            .await
    }

    /// Get rebuild info.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/rebuild`
    pub async fn get_rebuild_info(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/rebuild"),
                None,
                &[],
            )
            .await
    }

    /// Add SSH key.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/addsshkey`
    pub async fn add_ssh_key(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/addsshkey"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
