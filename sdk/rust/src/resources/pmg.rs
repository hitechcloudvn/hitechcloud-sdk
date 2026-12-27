// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! HiTechCloudPMG: mail filtering configuration and management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// HiTechCloudPMG: mail filtering configuration and management (`client.pmg`).
#[derive(Clone)]
pub struct PmgResource {
    t: Arc<Transport>,
}

impl PmgResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get config.
    ///
    /// `GET /service/{service_id}/htcpmg/config`
    pub async fn get_config(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpmg/config"),
                None,
                &[],
            )
            .await
    }

    /// Add domain.
    ///
    /// `POST /service/{service_id}/htcpmg/domains`
    pub async fn add_domain(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/htcpmg/domains"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Set transport.
    ///
    /// `POST /service/{service_id}/htcpmg/transport`
    pub async fn set_transport(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/htcpmg/transport"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get stats.
    ///
    /// `GET /service/{service_id}/htcpmg/stats`
    pub async fn get_stats(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcpmg/stats"),
                None,
                &[],
            )
            .await
    }
}
