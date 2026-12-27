// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! HiTechCloudIPAM: IP addresses, subnets, reverse DNS.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// HiTechCloudIPAM: IP addresses, subnets, reverse DNS (`client.ipam`).
#[derive(Clone)]
pub struct IpamResource {
    t: Arc<Transport>,
}

impl IpamResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List IPs.
    ///
    /// `GET /service/{service_id}/htcipam/ips`
    pub async fn list_ips(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcipam/ips"),
                None,
                &[],
            )
            .await
    }

    /// List subnets.
    ///
    /// `GET /service/{service_id}/htcipam/subnets`
    pub async fn list_subnets(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcipam/subnets"),
                None,
                &[],
            )
            .await
    }

    /// List rDNS.
    ///
    /// `GET /service/{service_id}/htcipam/rdns`
    pub async fn list_rdns(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/htcipam/rdns"),
                None,
                &[],
            )
            .await
    }

    /// Set rDNS.
    ///
    /// `POST /service/{service_id}/htcipam/rdns`
    pub async fn set_rdns(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/htcipam/rdns"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
