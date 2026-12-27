// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token (`client.proxmox_backup`).
#[derive(Clone)]
pub struct ProxmoxBackupResource {
    t: Arc<Transport>,
}

impl ProxmoxBackupResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get connection info.
    ///
    /// `GET /service/{service_id}/pbs`
    pub async fn get_connection_info(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pbs"),
                None,
                &[],
            )
            .await
    }

    /// Get credentials.
    ///
    /// `GET /service/{service_id}/pbs/credentials`
    pub async fn get_credentials(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pbs/credentials"),
                None,
                &[],
            )
            .await
    }

    /// Get usage.
    ///
    /// `GET /service/{service_id}/pbs/usage`
    pub async fn get_usage(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pbs/usage"),
                None,
                &[],
            )
            .await
    }

    /// Get metrics.
    ///
    /// `GET /service/{service_id}/pbs/metrics`
    pub async fn get_metrics(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pbs/metrics"),
                None,
                &[],
            )
            .await
    }

    /// List snapshots.
    ///
    /// `GET /service/{service_id}/pbs/snapshots`
    pub async fn list_snapshots(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pbs/snapshots"),
                None,
                &[],
            )
            .await
    }

    /// List groups.
    ///
    /// `GET /service/{service_id}/pbs/groups`
    pub async fn list_groups(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/pbs/groups"),
                None,
                &[],
            )
            .await
    }

    /// Change password.
    ///
    /// `POST /service/{service_id}/pbs/password`
    pub async fn change_password(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/pbs/password"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Rotate token.
    ///
    /// `POST /service/{service_id}/pbs/token`
    pub async fn rotate_token(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/pbs/token"),
                None,
                &[],
            )
            .await
    }

    /// Revoke token.
    ///
    /// `DELETE /service/{service_id}/pbs/token`
    pub async fn revoke_token(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/pbs/token"),
                None,
                &[],
            )
            .await
    }
}
