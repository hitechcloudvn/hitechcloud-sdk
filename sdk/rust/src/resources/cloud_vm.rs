// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE (`client.cloud_vm`).
#[derive(Clone)]
pub struct CloudVmResource {
    t: Arc<Transport>,
}

impl CloudVmResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get upgrade options.
    ///
    /// `GET /service/{service_id}/upgrade`
    pub async fn get_upgrade(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/upgrade"),
                None,
                &[],
            )
            .await
    }

    /// Upgrade VM.
    ///
    /// `POST /service/{service_id}/upgrade`
    pub async fn upgrade(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/upgrade"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get resources.
    ///
    /// `GET /service/{service_id}/resources`
    pub async fn get_resources(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/resources"),
                None,
                &[],
            )
            .await
    }

    /// Get VM templates.
    ///
    /// `GET /service/{service_id}/templates/{vm_id}`
    pub async fn get_templates(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/templates/{vm_id}"),
                None,
                &[],
            )
            .await
    }

    /// Get memory usage.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/usage/memory`
    pub async fn get_memory_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/usage/memory"),
                None,
                &[],
            )
            .await
    }

    /// List VM images.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/images`
    pub async fn list_vm_images(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/images"),
                None,
                &[],
            )
            .await
    }

    /// Create VM image.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/images`
    pub async fn create_vm_image(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/images"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Set boot order.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/boot`
    pub async fn set_boot_order(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/boot"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Toggle TUN/TAP.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/tuntap`
    pub async fn toggle_tun_tap(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/tuntap"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
