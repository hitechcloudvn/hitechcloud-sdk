// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Cloud Instance: full VM lifecycle management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// Cloud Instance: full VM lifecycle management (`client.cloud_instance`).
#[derive(Clone)]
pub struct CloudInstanceResource {
    t: Arc<Transport>,
}

impl CloudInstanceResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List VMs.
    ///
    /// `GET /service/{service_id}/vms`
    pub async fn list(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms"),
                None,
                &[],
            )
            .await
    }

    /// Create VM.
    ///
    /// `POST /service/{service_id}/vms`
    pub async fn create(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get VM.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}`
    pub async fn get(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete VM.
    ///
    /// `DELETE /service/{service_id}/vms/{vm_id}`
    pub async fn delete(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/vms/{vm_id}"),
                None,
                &[],
            )
            .await
    }

    /// Update VM.
    ///
    /// `PUT /service/{service_id}/vms/{vm_id}`
    pub async fn update(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/service/{service_id}/vms/{vm_id}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Stop VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/stop`
    pub async fn stop(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/stop"),
                None,
                &[],
            )
            .await
    }

    /// Start VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/start`
    pub async fn start(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/start"),
                None,
                &[],
            )
            .await
    }

    /// Reboot VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/reboot`
    pub async fn reboot(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/reboot"),
                None,
                &[],
            )
            .await
    }

    /// Reset password.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/resetpwd`
    pub async fn reset_password(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/resetpwd"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Rebuild VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/rebuild`
    pub async fn rebuild(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/rebuild"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List VM IPs.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/ips`
    pub async fn list_ips(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/ips"),
                None,
                &[],
            )
            .await
    }

    /// Add IP.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/ips`
    pub async fn add_ip(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/ips"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List interfaces.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/interfaces`
    pub async fn list_interfaces(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/interfaces"),
                None,
                &[],
            )
            .await
    }

    /// Get CPU usage.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/usage/cpu`
    pub async fn get_cpu_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/usage/cpu"),
                None,
                &[],
            )
            .await
    }

    /// Get network usage.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/usage/net`
    pub async fn get_net_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/usage/net"),
                None,
                &[],
            )
            .await
    }

    /// Get disk usage.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/usage/disk`
    pub async fn get_disk_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/usage/disk"),
                None,
                &[],
            )
            .await
    }

    /// List storage.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/storage`
    pub async fn list_storage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/storage"),
                None,
                &[],
            )
            .await
    }

    /// Resize storage.
    ///
    /// `PUT /service/{service_id}/vms/{vm_id}/storage/{disk_id}`
    pub async fn resize_storage(
        &self,
        service_id: i64,
        vm_id: i64,
        disk_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/service/{service_id}/vms/{vm_id}/storage/{disk_id}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List images.
    ///
    /// `GET /service/{service_id}/images`
    pub async fn list_images(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/images"),
                None,
                &[],
            )
            .await
    }

    /// Create image.
    ///
    /// `POST /service/{service_id}/images`
    pub async fn create_image(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/images"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get interface IPs.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/interfaces/{iface}/ips`
    pub async fn get_interface_ips(
        &self,
        service_id: i64,
        vm_id: i64,
        iface: &str,
    ) -> Result<Value> {
        let iface = segment(iface);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/interfaces/{iface}/ips"),
                None,
                &[],
            )
            .await
    }

    /// Delete IP.
    ///
    /// `DELETE /service/{service_id}/vms/{vm_id}/ips/{ip_id}`
    pub async fn delete_ip(&self, service_id: i64, vm_id: i64, ip_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/vms/{vm_id}/ips/{ip_id}"),
                None,
                &[],
            )
            .await
    }

    /// Get rDNS.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/rdns`
    pub async fn get_rdns(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/rdns"),
                None,
                &[],
            )
            .await
    }

    /// Set rDNS.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/rdns`
    pub async fn set_rdns(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/rdns"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Rebuild network.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/rebuild_network`
    pub async fn rebuild_network(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/rebuild_network"),
                None,
                &[],
            )
            .await
    }
}
