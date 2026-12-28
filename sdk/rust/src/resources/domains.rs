// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding (`client.domains`).
#[derive(Clone)]
pub struct DomainsResource {
    t: Arc<Transport>,
}

impl DomainsResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// WHOIS lookup.
    ///
    /// `GET /whois/{domain}`
    pub async fn whois(&self, domain: &str) -> Result<Value> {
        let domain = segment(domain);
        self.t
            .call(Method::GET, &format!("/whois/{domain}"), None, &[])
            .await
    }

    /// List domains.
    ///
    /// `GET /domain`
    pub async fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/domain", None, params).await
    }

    /// Get domain.
    ///
    /// `GET /domain/{domain_id}`
    pub async fn get(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/domain/{domain_id}"), None, &[])
            .await
    }

    /// Get domain by name.
    ///
    /// `GET /domain/name/{name}`
    pub async fn get_by_name(&self, name: &str) -> Result<Value> {
        let name = segment(name);
        self.t
            .call(Method::GET, &format!("/domain/name/{name}"), None, &[])
            .await
    }

    /// Get nameservers.
    ///
    /// `GET /domain/{domain_id}/ns`
    pub async fn get_nameservers(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/domain/{domain_id}/ns"), None, &[])
            .await
    }

    /// Set nameservers.
    ///
    /// `PUT /domain/{domain_id}/ns`
    pub async fn set_nameservers(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/domain/{domain_id}/ns"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get EPP code.
    ///
    /// `GET /domain/{domain_id}/epp`
    pub async fn get_epp_code(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/domain/{domain_id}/epp"), None, &[])
            .await
    }

    /// Sync domain.
    ///
    /// `POST /domain/{domain_id}/sync`
    pub async fn sync(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/domain/{domain_id}/sync"),
                None,
                &[],
            )
            .await
    }

    /// Get registrar lock.
    ///
    /// `GET /domain/{domain_id}/reglock`
    pub async fn get_reg_lock(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/{domain_id}/reglock"),
                None,
                &[],
            )
            .await
    }

    /// Set registrar lock.
    ///
    /// `PUT /domain/{domain_id}/reglock`
    pub async fn set_reg_lock(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/domain/{domain_id}/reglock"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Toggle ID protection.
    ///
    /// `PUT /domain/{domain_id}/idprotection`
    pub async fn toggle_id_protection(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/domain/{domain_id}/idprotection"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get domain contacts.
    ///
    /// `GET /domain/{domain_id}/contact`
    pub async fn get_contacts(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/{domain_id}/contact"),
                None,
                &[],
            )
            .await
    }

    /// Set domain contacts.
    ///
    /// `PUT /domain/{domain_id}/contact`
    pub async fn set_contacts(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/domain/{domain_id}/contact"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get email forwarding.
    ///
    /// `GET /domain/{domain_id}/emforwarding`
    pub async fn get_email_forwarding(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/{domain_id}/emforwarding"),
                None,
                &[],
            )
            .await
    }

    /// Set email forwarding.
    ///
    /// `PUT /domain/{domain_id}/emforwarding`
    pub async fn set_email_forwarding(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/domain/{domain_id}/emforwarding"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Check availability.
    ///
    /// `GET /domain/availability/{domain}`
    pub async fn check_availability(&self, domain: &str) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/domain/lookup",
                Some(serde_json::json!({ "name": domain })),
                &[],
            )
            .await
    }

    /// List domain orders.
    ///
    /// `GET /domain/order`
    pub async fn list_orders(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t
            .call(Method::GET, "/domain/order", None, params)
            .await
    }

    /// Create domain order.
    ///
    /// `POST /domain/order`
    pub async fn create_order(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/domain/order",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get order form.
    ///
    /// `GET /domain/order/{order_id}/form`
    pub async fn get_order_form(&self, order_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/order/{order_id}/form"),
                None,
                &[],
            )
            .await
    }

    /// Renew domain.
    ///
    /// `POST /domain/{domain_id}/renew`
    pub async fn renew(&self, domain_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/domain/{domain_id}/renew"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// WHOIS lookup v2.
    ///
    /// `GET /whoislookup/{domain}`
    pub async fn whois_lookup(&self, domain: &str) -> Result<Value> {
        let domain = segment(domain);
        self.t
            .call(Method::GET, &format!("/whoislookup/{domain}"), None, &[])
            .await
    }

    /// Get domain documents.
    ///
    /// `GET /domain/{domain_id}/documents`
    pub async fn get_documents(&self, domain_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/domain/{domain_id}/documents"),
                None,
                &[],
            )
            .await
    }
}
