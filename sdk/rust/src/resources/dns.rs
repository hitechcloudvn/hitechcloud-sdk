// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! DNS: zones and records management for services.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// DNS: zones and records management for services (`client.dns`).
#[derive(Clone)]
pub struct DnsResource {
    t: Arc<Transport>,
}

impl DnsResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List DNS zones.
    ///
    /// `GET /dns`
    pub async fn list_zones(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/dns", None, params).await
    }

    /// Create DNS zone.
    ///
    /// `POST /service/{service_id}/dns`
    pub async fn create_zone(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/dns"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get service DNS zones.
    ///
    /// `GET /service/{service_id}/dns`
    pub async fn get_zones(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/dns"),
                None,
                &[],
            )
            .await
    }

    /// Get DNS zone.
    ///
    /// `GET /service/{service_id}/dns/{zone_id}`
    pub async fn get_zone(&self, service_id: i64, zone_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/dns/{zone_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete DNS zone.
    ///
    /// `DELETE /service/{service_id}/dns/{zone_id}`
    pub async fn delete_zone(&self, service_id: i64, zone_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/dns/{zone_id}"),
                None,
                &[],
            )
            .await
    }

    /// Create record.
    ///
    /// `POST /service/{service_id}/dns/{zone_id}/records`
    pub async fn create_record(
        &self,
        service_id: i64,
        zone_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/dns/{zone_id}/records"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Update record.
    ///
    /// `PUT /service/{service_id}/dns/{zone_id}/records/{record_id}`
    pub async fn update_record(
        &self,
        service_id: i64,
        zone_id: i64,
        record_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/service/{service_id}/dns/{zone_id}/records/{record_id}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete record.
    ///
    /// `DELETE /service/{service_id}/dns/{zone_id}/records/{record_id}`
    pub async fn delete_record(
        &self,
        service_id: i64,
        zone_id: i64,
        record_id: i64,
    ) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/dns/{zone_id}/records/{record_id}"),
                None,
                &[],
            )
            .await
    }
}
