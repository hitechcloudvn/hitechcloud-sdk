// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth (`client.proxmox`).
#[derive(Clone)]
pub struct ProxmoxResource {
    t: Arc<Transport>,
}

impl ProxmoxResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get status.
    ///
    /// `GET /service/{service_id}/htcpve/status`
    pub async fn get_status(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpve/status"),
                None,
                &[],
            )
            .await
    }

    /// Power action.
    ///
    /// `POST /service/{service_id}/htcpve/power`
    pub async fn power_action(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/htcpve/power"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List VMs.
    ///
    /// `GET /service/{service_id}/htcpve/vms`
    pub async fn list_vms(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpve/vms"),
                None,
                &[],
            )
            .await
    }

    /// List IPs.
    ///
    /// `GET /service/{service_id}/htcpve/ips`
    pub async fn list_ips(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpve/ips"),
                None,
                &[],
            )
            .await
    }

    /// Set rDNS.
    ///
    /// `POST /service/{service_id}/htcpve/rdns`
    pub async fn set_rdns(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/htcpve/rdns"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List backups.
    ///
    /// `GET /service/{service_id}/htcpve/backups`
    pub async fn list_backups(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpve/backups"),
                None,
                &[],
            )
            .await
    }

    /// Create backup.
    ///
    /// `POST /service/{service_id}/htcpve/backups`
    pub async fn create_backup(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/htcpve/backups"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List snapshots.
    ///
    /// `GET /service/{service_id}/htcpve/snapshots`
    pub async fn list_snapshots(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpve/snapshots"),
                None,
                &[],
            )
            .await
    }

    /// Create snapshot.
    ///
    /// `POST /service/{service_id}/htcpve/snapshots`
    pub async fn create_snapshot(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/htcpve/snapshots"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get bandwidth usage.
    ///
    /// `GET /service/{service_id}/htcpve/usage`
    pub async fn get_bandwidth_usage(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpve/usage"),
                None,
                &[],
            )
            .await
    }
}
