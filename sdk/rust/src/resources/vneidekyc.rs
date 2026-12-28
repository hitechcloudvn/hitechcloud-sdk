// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! VNeIDEKYC: eKYC identity verification and organization verification.

use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::{Error, Result};

/// VNeIDEKYC: eKYC identity verification and organization verification (`client.vneidekyc`).
#[derive(Clone)]
pub struct VNeIdeKycResource {
    #[allow(dead_code)]
    t: Arc<Transport>,
}

impl VNeIdeKycResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Start personal eKYC.
    ///
    /// `GET /vneidekyc/ekyc/session`
    ///
    /// **Deprecated:** `GET vneidekyc/ekyc/session` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn start_personal_ekyc(&self, params: &[(&str, &str)]) -> Result<Value> {
        let _ = (params,);
        Err(Error::not_available(
            "VNeIdeKyc::start_personal_ekyc",
            "GET vneidekyc/ekyc/session",
            "use the client area",
        ))
    }

    /// Get eKYC session.
    ///
    /// `GET /vneidekyc/ekyc/session/{session_hash}`
    ///
    /// **Deprecated:** `GET vneidekyc/ekyc/session/{session_hash}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_ekyc_session(&self, session_hash: &str) -> Result<Value> {
        let _ = (session_hash,);
        Err(Error::not_available(
            "VNeIdeKyc::get_ekyc_session",
            "GET vneidekyc/ekyc/session/{session_hash}",
            "use the client area",
        ))
    }

    /// List client sessions.
    ///
    /// `GET /vneidekyc/ekyc/list/{client_id}`
    ///
    /// **Deprecated:** `GET vneidekyc/ekyc/list/{client_id}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn list_client_sessions(&self, client_id: i64) -> Result<Value> {
        let _ = (client_id,);
        Err(Error::not_available(
            "VNeIdeKyc::list_client_sessions",
            "GET vneidekyc/ekyc/list/{client_id}",
            "use the client area",
        ))
    }

    /// Upload file.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/upload`
    ///
    /// **Deprecated:** `POST vneidekyc/ekyc/{session_hash}/upload` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn upload_file(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (session_hash, data);
        Err(Error::not_available(
            "VNeIdeKyc::upload_file",
            "POST vneidekyc/ekyc/{session_hash}/upload",
            "use the client area",
        ))
    }

    /// Submit eKYC.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/submit`
    ///
    /// **Deprecated:** `POST vneidekyc/ekyc/{session_hash}/submit` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn submit_ekyc(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (session_hash, data);
        Err(Error::not_available(
            "VNeIdeKyc::submit_ekyc",
            "POST vneidekyc/ekyc/{session_hash}/submit",
            "use the client area",
        ))
    }

    /// Cancel session.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/cancel`
    ///
    /// **Deprecated:** `POST vneidekyc/ekyc/{session_hash}/cancel` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn cancel_session(&self, session_hash: &str) -> Result<Value> {
        let _ = (session_hash,);
        Err(Error::not_available(
            "VNeIdeKyc::cancel_session",
            "POST vneidekyc/ekyc/{session_hash}/cancel",
            "use the client area",
        ))
    }

    /// Accept eKYC.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/accept`
    ///
    /// **Deprecated:** `POST vneidekyc/ekyc/{session_hash}/accept` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn accept_ekyc(&self, session_hash: &str) -> Result<Value> {
        let _ = (session_hash,);
        Err(Error::not_available(
            "VNeIdeKyc::accept_ekyc",
            "POST vneidekyc/ekyc/{session_hash}/accept",
            "use the client area",
        ))
    }

    /// Reject eKYC.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/reject`
    ///
    /// **Deprecated:** `POST vneidekyc/ekyc/{session_hash}/reject` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn reject_ekyc(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (session_hash, data);
        Err(Error::not_available(
            "VNeIdeKyc::reject_ekyc",
            "POST vneidekyc/ekyc/{session_hash}/reject",
            "use the client area",
        ))
    }

    /// Lookup organization.
    ///
    /// `POST /vneidekyc/org/lookup`
    ///
    /// **Deprecated:** `POST vneidekyc/org/lookup` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn lookup_organization(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "VNeIdeKyc::lookup_organization",
            "POST vneidekyc/org/lookup",
            "use the client area",
        ))
    }

    /// Start org verification.
    ///
    /// `POST /vneidekyc/org/start`
    ///
    /// **Deprecated:** `POST vneidekyc/org/start` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn start_org_verification(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "VNeIdeKyc::start_org_verification",
            "POST vneidekyc/org/start",
            "use the client area",
        ))
    }

    /// Get organization.
    ///
    /// `GET /vneidekyc/org/{org_hash}`
    ///
    /// **Deprecated:** `GET vneidekyc/org/{org_hash}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_organization(&self, org_hash: &str) -> Result<Value> {
        let _ = (org_hash,);
        Err(Error::not_available(
            "VNeIdeKyc::get_organization",
            "GET vneidekyc/org/{org_hash}",
            "use the client area",
        ))
    }

    /// Accept organization.
    ///
    /// `POST /vneidekyc/org/{org_hash}/accept`
    ///
    /// **Deprecated:** `POST vneidekyc/org/{org_hash}/accept` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn accept_organization(&self, org_hash: &str) -> Result<Value> {
        let _ = (org_hash,);
        Err(Error::not_available(
            "VNeIdeKyc::accept_organization",
            "POST vneidekyc/org/{org_hash}/accept",
            "use the client area",
        ))
    }

    /// Reject organization.
    ///
    /// `POST /vneidekyc/org/{org_hash}/reject`
    ///
    /// **Deprecated:** `POST vneidekyc/org/{org_hash}/reject` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn reject_organization(
        &self,
        org_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let _ = (org_hash, data);
        Err(Error::not_available(
            "VNeIdeKyc::reject_organization",
            "POST vneidekyc/org/{org_hash}/reject",
            "use the client area",
        ))
    }

    /// Upload signed PDF.
    ///
    /// `POST /vneidekyc/pdf/upload`
    ///
    /// **Deprecated:** `POST vneidekyc/pdf/upload` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn upload_signed_pdf(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        let _ = (data,);
        Err(Error::not_available(
            "VNeIdeKyc::upload_signed_pdf",
            "POST vneidekyc/pdf/upload",
            "use the client area",
        ))
    }

    /// Get signed PDF.
    ///
    /// `GET /vneidekyc/pdf/{pdf_hash}`
    ///
    /// **Deprecated:** `GET vneidekyc/pdf/{pdf_hash}` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_signed_pdf(&self, pdf_hash: &str) -> Result<Value> {
        let _ = (pdf_hash,);
        Err(Error::not_available(
            "VNeIdeKyc::get_signed_pdf",
            "GET vneidekyc/pdf/{pdf_hash}",
            "use the client area",
        ))
    }

    /// Get client status.
    ///
    /// `GET /vneidekyc/client/{client_id}/status`
    ///
    /// **Deprecated:** `GET vneidekyc/client/{client_id}/status` is not part of the HiTechCloud User API; returns
    /// [`Error::EndpointNotAvailable`] without sending a request.
    pub async fn get_client_status(&self, client_id: i64) -> Result<Value> {
        let _ = (client_id,);
        Err(Error::not_available(
            "VNeIdeKyc::get_client_status",
            "GET vneidekyc/client/{client_id}/status",
            "use the client area",
        ))
    }
}
