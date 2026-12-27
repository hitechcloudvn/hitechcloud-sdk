// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! PasskeyV2: passkey-based MFA management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// PasskeyV2: passkey-based MFA management (`client.passkey_v2`).
#[derive(Clone)]
pub struct PasskeyV2Resource {
    t: Arc<Transport>,
}

impl PasskeyV2Resource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get MFA status.
    ///
    /// `GET /passkeyv2/status/{user_type}/{user_id}`
    pub async fn get_mfa_status(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let user_type = segment(user_type);
        self.t
            .call(
                Method::GET,
                &format!("/passkeyv2/status/{user_type}/{user_id}"),
                None,
                &[],
            )
            .await
    }

    /// List credentials.
    ///
    /// `GET /passkeyv2/credentials/{user_type}/{user_id}`
    pub async fn list_credentials(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let user_type = segment(user_type);
        self.t
            .call(
                Method::GET,
                &format!("/passkeyv2/credentials/{user_type}/{user_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete credential.
    ///
    /// `POST /passkeyv2/credentials/{user_type}/{user_id}/delete`
    pub async fn delete_credential(
        &self,
        user_type: &str,
        user_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let user_type = segment(user_type);
        self.t
            .call(
                Method::POST,
                &format!("/passkeyv2/credentials/{user_type}/{user_id}/delete"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Send email OTP.
    ///
    /// `POST /passkeyv2/email_otp/send`
    pub async fn send_email_otp(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/passkeyv2/email_otp/send",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Verify email OTP.
    ///
    /// `POST /passkeyv2/email_otp/verify`
    pub async fn verify_email_otp(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/passkeyv2/email_otp/verify",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Disable MFA.
    ///
    /// `POST /passkeyv2/disable/{user_type}/{user_id}`
    pub async fn disable_mfa(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let user_type = segment(user_type);
        self.t
            .call(
                Method::POST,
                &format!("/passkeyv2/disable/{user_type}/{user_id}"),
                None,
                &[],
            )
            .await
    }
}
