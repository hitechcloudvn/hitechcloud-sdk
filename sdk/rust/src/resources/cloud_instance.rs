// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Cloud Instance: full VM lifecycle management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::{Error, Result};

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
    ///
    /// **Deprecated:** `POST service/{service_id}/vms/{vm_id}/ips` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn add_ip(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (service_id, vm_id, data);
        Err(Error::not_available(
            "CloudInstance::add_ip",
            "POST service/{service_id}/vms/{vm_id}/ips",
            "IPs are listed with CloudInstance::list_ips; add/remove them in the client area",
        ))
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
    ///
    /// **Deprecated:** `GET service/{service_id}/vms/{vm_id}/usage/disk` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_disk_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        let _ = (service_id, vm_id);
        Err(Error::not_available(
            "CloudInstance::get_disk_usage",
            "GET service/{service_id}/vms/{vm_id}/usage/disk",
            "use the client area",
        ))
    }

    /// List storage.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/storage`
    ///
    /// **Deprecated:** `GET service/{service_id}/vms/{vm_id}/storage` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn list_storage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        let _ = (service_id, vm_id);
        Err(Error::not_available(
            "CloudInstance::list_storage",
            "GET service/{service_id}/vms/{vm_id}/storage",
            "use the client area",
        ))
    }

    /// Resize storage.
    ///
    /// `PUT /service/{service_id}/vms/{vm_id}/storage/{disk_id}`
    ///
    /// **Deprecated:** `PUT service/{service_id}/vms/{vm_id}/storage/{disk_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn resize_storage(
        &self,
        service_id: i64,
        vm_id: i64,
        disk_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (service_id, vm_id, disk_id, data);
        Err(Error::not_available(
            "CloudInstance::resize_storage",
            "PUT service/{service_id}/vms/{vm_id}/storage/{disk_id}",
            "use the client area",
        ))
    }

    /// List images.
    ///
    /// `GET /service/{service_id}/images`
    ///
    /// **Deprecated:** `GET service/{service_id}/images` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn list_images(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "CloudInstance::list_images",
            "GET service/{service_id}/images",
            "use the client area",
        ))
    }

    /// Create image.
    ///
    /// `POST /service/{service_id}/images`
    ///
    /// **Deprecated:** `POST service/{service_id}/images` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn create_image(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (service_id, data);
        Err(Error::not_available(
            "CloudInstance::create_image",
            "POST service/{service_id}/images",
            "use the client area",
        ))
    }

    /// Get interface IPs.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/ips?iface={iface}`
    pub async fn get_interface_ips(
        &self,
        service_id: i64,
        vm_id: i64,
        iface: &str,
    ) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/ips"),
                None,
                &[("iface", iface)],
            )
            .await
    }

    /// Delete IP.
    ///
    /// `DELETE /service/{service_id}/vms/{vm_id}/ips/{ip_id}`
    ///
    /// **Deprecated:** `DELETE service/{service_id}/vms/{vm_id}/ips/{ip_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn delete_ip(&self, service_id: i64, vm_id: i64, ip_id: i64) -> Result<Value> {
        let _ = (service_id, vm_id, ip_id);
        Err(Error::not_available(
            "CloudInstance::delete_ip",
            "DELETE service/{service_id}/vms/{vm_id}/ips/{ip_id}",
            "IPs are listed with CloudInstance::list_ips; add/remove them in the client area",
        ))
    }

    /// Get rDNS.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/rdns`
    ///
    /// **Deprecated:** `GET service/{service_id}/vms/{vm_id}/rdns` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_rdns(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        let _ = (service_id, vm_id);
        Err(Error::not_available(
            "CloudInstance::get_rdns",
            "GET service/{service_id}/vms/{vm_id}/rdns",
            "use NetworkServices::get_rdns/set_rdns (service/{id}/rdns)",
        ))
    }

    /// Set rDNS.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/rdns`
    ///
    /// **Deprecated:** `POST service/{service_id}/vms/{vm_id}/rdns` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn set_rdns(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (service_id, vm_id, data);
        Err(Error::not_available(
            "CloudInstance::set_rdns",
            "POST service/{service_id}/vms/{vm_id}/rdns",
            "use NetworkServices::get_rdns/set_rdns (service/{id}/rdns)",
        ))
    }

    /// Rebuild network.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/rebuild_network`
    ///
    /// **Deprecated:** `POST service/{service_id}/vms/{vm_id}/rebuild_network` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn rebuild_network(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        let _ = (service_id, vm_id);
        Err(Error::not_available(
            "CloudInstance::rebuild_network",
            "POST service/{service_id}/vms/{vm_id}/rebuild_network",
            "use the client area",
        ))
    }
}
