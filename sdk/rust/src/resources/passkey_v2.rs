// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! PasskeyV2: passkey-based MFA management.

use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::{Error, Result};

/// PasskeyV2: passkey-based MFA management (`client.passkey_v2`).
#[derive(Clone)]
pub struct PasskeyV2Resource {
    #[allow(dead_code)]
    t: Arc<Transport>,
}

impl PasskeyV2Resource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get MFA status.
    ///
    /// `GET /passkeyv2/status/{user_type}/{user_id}`
    ///
    /// **Deprecated:** `GET passkeyv2/status/{user_type}/{user_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_mfa_status(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let _ = (user_type, user_id);
        Err(Error::not_available(
            "PasskeyV2::get_mfa_status",
            "GET passkeyv2/status/{user_type}/{user_id}",
            "use the client area",
        ))
    }

    /// List credentials.
    ///
    /// `GET /passkeyv2/credentials/{user_type}/{user_id}`
    ///
    /// **Deprecated:** `GET passkeyv2/credentials/{user_type}/{user_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn list_credentials(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let _ = (user_type, user_id);
        Err(Error::not_available(
            "PasskeyV2::list_credentials",
            "GET passkeyv2/credentials/{user_type}/{user_id}",
            "use the client area",
        ))
    }

    /// Delete credential.
    ///
    /// `POST /passkeyv2/credentials/{user_type}/{user_id}/delete`
    ///
    /// **Deprecated:** `POST passkeyv2/credentials/{user_type}/{user_id}/delete` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn delete_credential(
        &self,
        user_type: &str,
        user_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (user_type, user_id, data);
        Err(Error::not_available(
            "PasskeyV2::delete_credential",
            "POST passkeyv2/credentials/{user_type}/{user_id}/delete",
            "use the client area",
        ))
    }

    /// Send email OTP.
    ///
    /// `POST /passkeyv2/email_otp/send`
    ///
    /// **Deprecated:** `POST passkeyv2/email_otp/send` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn send_email_otp(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "PasskeyV2::send_email_otp",
            "POST passkeyv2/email_otp/send",
            "use the client area",
        ))
    }

    /// Verify email OTP.
    ///
    /// `POST /passkeyv2/email_otp/verify`
    ///
    /// **Deprecated:** `POST passkeyv2/email_otp/verify` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn verify_email_otp(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "PasskeyV2::verify_email_otp",
            "POST passkeyv2/email_otp/verify",
            "use the client area",
        ))
    }

    /// Disable MFA.
    ///
    /// `POST /passkeyv2/disable/{user_type}/{user_id}`
    ///
    /// **Deprecated:** `POST passkeyv2/disable/{user_type}/{user_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn disable_mfa(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let _ = (user_type, user_id);
        Err(Error::not_available(
            "PasskeyV2::disable_mfa",
            "POST passkeyv2/disable/{user_type}/{user_id}",
            "use the client area",
        ))
    }
}
