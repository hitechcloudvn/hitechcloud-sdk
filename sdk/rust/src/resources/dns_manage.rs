// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! DNS Manage: domain DNS records, DNSSEC, nameserver registration.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::{Error, Result};

/// DNS Manage: domain DNS records, DNSSEC, nameserver registration (`client.dns_manage`).
#[derive(Clone)]
pub struct DnsManageResource {
    t: Arc<Transport>,
}

impl DnsManageResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Register nameservers.
    ///
    /// `POST /domain/{domain_id}/reg`
    pub async fn register_nameservers(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/domain/{domain_id}/reg"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get DNS records.
    ///
    /// `GET /domain/{domain_id}/dns`
    pub async fn get_records(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/domain/{domain_id}/dns"), None, &[])
            .await
    }

    /// Create DNS record.
    ///
    /// `POST /domain/{domain_id}/dns`
    pub async fn create_record(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/domain/{domain_id}/dns"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Update DNS record.
    ///
    /// `PUT /domain/{domain_id}/dns/{index}`
    pub async fn update_record(
        &self,
        domain_id: i64,
        index: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/domain/{domain_id}/dns/{index}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete DNS record.
    ///
    /// `DELETE /domain/{domain_id}/dns/{index}`
    pub async fn delete_record(&self, domain_id: i64, index: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/domain/{domain_id}/dns/{index}"),
                None,
                &[],
            )
            .await
    }

    /// Get record types.
    ///
    /// `GET /domain/{domain_id}/dns/types`
    pub async fn get_record_types(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/{domain_id}/dns/types"),
                None,
                &[],
            )
            .await
    }

    /// Get DNSSEC flags.
    ///
    /// `GET /domain/{domain_id}/dnssec/flags`
    pub async fn get_dnssec_flags(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/{domain_id}/dnssec/flags"),
                None,
                &[],
            )
            .await
    }

    /// Get DNSSEC records.
    ///
    /// `GET /domain/{domain_id}/dnssec`
    pub async fn get_dnssec(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/{domain_id}/dnssec"),
                None,
                &[],
            )
            .await
    }

    /// Create DNSSEC record.
    ///
    /// `PUT /domain/{domain_id}/dnssec`
    pub async fn create_dnssec(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/domain/{domain_id}/dnssec"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete DNSSEC record.
    ///
    /// `DELETE /domain/{domain_id}/dnssec/{key}`; the key is `data.key` (or `data.id`).
    pub async fn delete_dnssec(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let data = serde_json::to_value(data)?;
        let key = ["key", "id"]
            .iter()
            .filter_map(|k| data.get(*k))
            .find_map(|v| match v {
                Value::String(s) if !s.is_empty() => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .ok_or_else(|| {
                Error::InvalidArgument("DnsManage::delete_dnssec: data.key is required".into())
            })?;
        let key = segment(&key);
        self.t
            .call(
                Method::DELETE,
                &format!("/domain/{domain_id}/dnssec/{key}"),
                None,
                &[],
            )
            .await
    }
}
