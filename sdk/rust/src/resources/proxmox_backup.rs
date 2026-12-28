// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token.

use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::{Error, Result};

/// Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token (`client.proxmox_backup`).
#[derive(Clone)]
pub struct ProxmoxBackupResource {
    #[allow(dead_code)]
    t: Arc<Transport>,
}

impl ProxmoxBackupResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get connection info.
    ///
    /// `GET /service/{service_id}/pbs`
    ///
    /// **Deprecated:** `GET service/{service_id}/pbs` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_connection_info(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::get_connection_info",
            "GET service/{service_id}/pbs",
            "use the client area",
        ))
    }

    /// Get credentials.
    ///
    /// `GET /service/{service_id}/pbs/credentials`
    ///
    /// **Deprecated:** `GET service/{service_id}/pbs/credentials` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_credentials(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::get_credentials",
            "GET service/{service_id}/pbs/credentials",
            "use the client area",
        ))
    }

    /// Get usage.
    ///
    /// `GET /service/{service_id}/pbs/usage`
    ///
    /// **Deprecated:** `GET service/{service_id}/pbs/usage` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_usage(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::get_usage",
            "GET service/{service_id}/pbs/usage",
            "use the client area",
        ))
    }

    /// Get metrics.
    ///
    /// `GET /service/{service_id}/pbs/metrics`
    ///
    /// **Deprecated:** `GET service/{service_id}/pbs/metrics` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_metrics(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::get_metrics",
            "GET service/{service_id}/pbs/metrics",
            "use the client area",
        ))
    }

    /// List snapshots.
    ///
    /// `GET /service/{service_id}/pbs/snapshots`
    ///
    /// **Deprecated:** `GET service/{service_id}/pbs/snapshots` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn list_snapshots(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::list_snapshots",
            "GET service/{service_id}/pbs/snapshots",
            "use the client area",
        ))
    }

    /// List groups.
    ///
    /// `GET /service/{service_id}/pbs/groups`
    ///
    /// **Deprecated:** `GET service/{service_id}/pbs/groups` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn list_groups(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::list_groups",
            "GET service/{service_id}/pbs/groups",
            "use the client area",
        ))
    }

    /// Change password.
    ///
    /// `POST /service/{service_id}/pbs/password`
    ///
    /// **Deprecated:** `POST service/{service_id}/pbs/password` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn change_password(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (service_id, data);
        Err(Error::not_available(
            "ProxmoxBackup::change_password",
            "POST service/{service_id}/pbs/password",
            "use the client area",
        ))
    }

    /// Rotate token.
    ///
    /// `POST /service/{service_id}/pbs/token`
    ///
    /// **Deprecated:** `POST service/{service_id}/pbs/token` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn rotate_token(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::rotate_token",
            "POST service/{service_id}/pbs/token",
            "use the client area",
        ))
    }

    /// Revoke token.
    ///
    /// `DELETE /service/{service_id}/pbs/token`
    ///
    /// **Deprecated:** `DELETE service/{service_id}/pbs/token` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn revoke_token(&self, service_id: i64) -> Result<Value> {
        let _ = (service_id,);
        Err(Error::not_available(
            "ProxmoxBackup::revoke_token",
            "DELETE service/{service_id}/pbs/token",
            "use the client area",
        ))
    }
}
