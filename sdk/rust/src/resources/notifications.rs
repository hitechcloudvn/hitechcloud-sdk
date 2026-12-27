// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Notifications: manage notification preferences.

use std::sync::Arc;

use reqwest::Method;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Notifications: manage notification preferences (`client.notifications`).
#[derive(Clone)]
pub struct NotificationsResource {
    t: Arc<Transport>,
}

impl NotificationsResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List notifications.
    ///
    /// `GET /notifications`
    pub async fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t
            .call(Method::GET, "/notifications", None, params)
            .await
    }

    /// Get new notifications.
    ///
    /// `GET /notifications/new`
    pub async fn get_new(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/notifications/new", None, &[])
            .await
    }

    /// Acknowledge notification.
    ///
    /// `PUT /notifications/{notification_id}/ack`
    pub async fn acknowledge(&self, notification_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::PUT,
                &format!("/notifications/{notification_id}/ack"),
                None,
                &[],
            )
            .await
    }
}
