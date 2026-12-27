// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! User Profile: view/update account details, logs.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// User Profile: view/update account details, logs (`client.users`).
#[derive(Clone)]
pub struct UsersResource {
    t: Arc<Transport>,
}

impl UsersResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get user details.
    ///
    /// `GET /details`
    pub async fn get_details(&self) -> Result<Value> {
        self.t.call(Method::GET, "/details", None, &[]).await
    }

    /// Update user details.
    ///
    /// `PUT /details`
    pub async fn update_details(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                "/details",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get user logs.
    ///
    /// `GET /logs`
    pub async fn get_logs(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/logs", None, params).await
    }
}
