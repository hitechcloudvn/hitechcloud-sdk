// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! EmailMfaV2: email-based MFA management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// EmailMfaV2: email-based MFA management (`client.email_mfa_v2`).
#[derive(Clone)]
pub struct EmailMfaV2Resource {
    t: Arc<Transport>,
}

impl EmailMfaV2Resource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get MFA status.
    ///
    /// `GET /email_mfa_v2/status/{user_type}/{user_id}`
    pub async fn get_mfa_status(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let user_type = segment(user_type);
        self.t
            .call(
                Method::GET,
                &format!("/email_mfa_v2/status/{user_type}/{user_id}"),
                None,
                &[],
            )
            .await
    }

    /// Send code.
    ///
    /// `POST /email_mfa_v2/send`
    pub async fn send_code(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/email_mfa_v2/send",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Verify code.
    ///
    /// `POST /email_mfa_v2/verify`
    pub async fn verify_code(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/email_mfa_v2/verify",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List active codes.
    ///
    /// `GET /email_mfa_v2/list/{user_type}/{user_id}`
    pub async fn list_active_codes(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let user_type = segment(user_type);
        self.t
            .call(
                Method::GET,
                &format!("/email_mfa_v2/list/{user_type}/{user_id}"),
                None,
                &[],
            )
            .await
    }

    /// Revoke all codes.
    ///
    /// `POST /email_mfa_v2/revokeall`
    pub async fn revoke_all_codes(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/email_mfa_v2/revokeall",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Disable MFA.
    ///
    /// `POST /email_mfa_v2/disable`
    pub async fn disable_mfa(&self) -> Result<Value> {
        self.t
            .call(Method::POST, "/email_mfa_v2/disable", None, &[])
            .await
    }
}
