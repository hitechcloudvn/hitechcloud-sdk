// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Contacts: manage account contacts.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Contacts: manage account contacts (`client.contacts`).
#[derive(Clone)]
pub struct ContactsResource {
    t: Arc<Transport>,
}

impl ContactsResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List contacts.
    ///
    /// `GET /contact`
    pub async fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/contact", None, params).await
    }

    /// Create contact.
    ///
    /// `POST /contact`
    pub async fn create(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/contact",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get contact privileges.
    ///
    /// `GET /contact/privileges`
    pub async fn get_privileges(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/contact/privileges", None, &[])
            .await
    }

    /// Get contact.
    ///
    /// `GET /contact/{contact_id}`
    pub async fn get(&self, contact_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/contact/{contact_id}"), None, &[])
            .await
    }

    /// Update contact.
    ///
    /// `PUT /contact/{contact_id}`
    pub async fn update(&self, contact_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/contact/{contact_id}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
