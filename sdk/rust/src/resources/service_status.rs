// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Service Status: list and manage service statuses.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Service Status: list and manage service statuses (`client.service_status`).
#[derive(Clone)]
pub struct ServiceStatusResource {
    t: Arc<Transport>,
}

impl ServiceStatusResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List statuses.
    ///
    /// `GET /statuses`
    pub async fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/statuses", None, params).await
    }

    /// Update status.
    ///
    /// `PUT /statuses/{status_id}`
    pub async fn update(&self, status_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/statuses/{status_id}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
