// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! EmailMfaV2: email-based MFA management.

use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::{Error, Result};

/// EmailMfaV2: email-based MFA management (`client.email_mfa_v2`).
#[derive(Clone)]
pub struct EmailMfaV2Resource {
    #[allow(dead_code)]
    t: Arc<Transport>,
}

impl EmailMfaV2Resource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get MFA status.
    ///
    /// `GET /email_mfa_v2/status/{user_type}/{user_id}`
    ///
    /// **Deprecated:** `GET email_mfa_v2/status/{user_type}/{user_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_mfa_status(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let _ = (user_type, user_id);
        Err(Error::not_available(
            "EmailMfaV2::get_mfa_status",
            "GET email_mfa_v2/status/{user_type}/{user_id}",
            "use the client area",
        ))
    }

    /// Send code.
    ///
    /// `POST /email_mfa_v2/send`
    ///
    /// **Deprecated:** `POST email_mfa_v2/send` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn send_code(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "EmailMfaV2::send_code",
            "POST email_mfa_v2/send",
            "use the client area",
        ))
    }

    /// Verify code.
    ///
    /// `POST /email_mfa_v2/verify`
    ///
    /// **Deprecated:** `POST email_mfa_v2/verify` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn verify_code(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "EmailMfaV2::verify_code",
            "POST email_mfa_v2/verify",
            "use the client area",
        ))
    }

    /// List active codes.
    ///
    /// `GET /email_mfa_v2/list/{user_type}/{user_id}`
    ///
    /// **Deprecated:** `GET email_mfa_v2/list/{user_type}/{user_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn list_active_codes(&self, user_type: &str, user_id: i64) -> Result<Value> {
        let _ = (user_type, user_id);
        Err(Error::not_available(
            "EmailMfaV2::list_active_codes",
            "GET email_mfa_v2/list/{user_type}/{user_id}",
            "use the client area",
        ))
    }

    /// Revoke all codes.
    ///
    /// `POST /email_mfa_v2/revokeall`
    ///
    /// **Deprecated:** `POST email_mfa_v2/revokeall` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn revoke_all_codes(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "EmailMfaV2::revoke_all_codes",
            "POST email_mfa_v2/revokeall",
            "use the client area",
        ))
    }

    /// Disable MFA.
    ///
    /// `POST /email_mfa_v2/disable`
    ///
    /// **Deprecated:** `POST email_mfa_v2/disable` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn disable_mfa(&self) -> Result<Value> {
        Err(Error::not_available(
            "EmailMfaV2::disable_mfa",
            "POST email_mfa_v2/disable",
            "use the client area",
        ))
    }
}
