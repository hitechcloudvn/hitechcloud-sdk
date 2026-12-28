// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::{Error, Result};

/// Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces (`client.cloud_service`).
#[derive(Clone)]
pub struct CloudServiceResource {
    t: Arc<Transport>,
}

impl CloudServiceResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Shutdown VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/shutdown`
    pub async fn shutdown(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/shutdown"),
                None,
                &[],
            )
            .await
    }

    /// Reset VM.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/reset`
    pub async fn reset(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/reset"),
                None,
                &[],
            )
            .await
    }

    /// Set hostname.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/hostname`
    ///
    /// **Deprecated:** `POST service/{service_id}/vms/{vm_id}/hostname` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn set_hostname(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (service_id, vm_id, data);
        Err(Error::not_available(
            "CloudService::set_hostname",
            "POST service/{service_id}/vms/{vm_id}/hostname",
            "use BareMetal::set_hostname (service/{id}/hostname)",
        ))
    }

    /// Get IP pool.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/ippool`
    pub async fn get_ip_pool(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/ippool"),
                None,
                &[],
            )
            .await
    }

    /// Assign IP.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/ippool/{pool}`
    pub async fn assign_ip(&self, service_id: i64, vm_id: i64, pool: &str) -> Result<Value> {
        let pool = segment(pool);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/ippool/{pool}"),
                None,
                &[],
            )
            .await
    }

    /// List networks.
    ///
    /// `GET /service/{service_id}/networks`
    pub async fn list_networks(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/networks"),
                None,
                &[],
            )
            .await
    }

    /// Create interface.
    ///
    /// `POST /service/{service_id}/vms/{vm_id}/interfaces`
    pub async fn create_interface(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/vms/{vm_id}/interfaces"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get interface.
    ///
    /// `GET /service/{service_id}/vms/{vm_id}/interfaces/{iface}`
    pub async fn get_interface(&self, service_id: i64, vm_id: i64, iface: &str) -> Result<Value> {
        let iface = segment(iface);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vms/{vm_id}/interfaces/{iface}"),
                None,
                &[],
            )
            .await
    }

    /// Update interface.
    ///
    /// `PUT /service/{service_id}/vms/{vm_id}/interfaces/{iface}`
    pub async fn update_interface(
        &self,
        service_id: i64,
        vm_id: i64,
        iface: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let iface = segment(iface);
        self.t
            .call(
                Method::PUT,
                &format!("/service/{service_id}/vms/{vm_id}/interfaces/{iface}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete interface.
    ///
    /// `DELETE /service/{service_id}/vms/{vm_id}/interfaces/{iface}`
    pub async fn delete_interface(
        &self,
        service_id: i64,
        vm_id: i64,
        iface: &str,
    ) -> Result<Value> {
        let iface = segment(iface);
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/vms/{vm_id}/interfaces/{iface}"),
                None,
                &[],
            )
            .await
    }
}
