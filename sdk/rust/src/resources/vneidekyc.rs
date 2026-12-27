// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! VNeIDEKYC: eKYC identity verification and organization verification.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// VNeIDEKYC: eKYC identity verification and organization verification (`client.vneidekyc`).
#[derive(Clone)]
pub struct VNeIdeKycResource {
    t: Arc<Transport>,
}

impl VNeIdeKycResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Start personal eKYC.
    ///
    /// `GET /vneidekyc/ekyc/session`
    pub async fn start_personal_ekyc(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t
            .call(Method::GET, "/vneidekyc/ekyc/session", None, params)
            .await
    }

    /// Get eKYC session.
    ///
    /// `GET /vneidekyc/ekyc/session/{session_hash}`
    pub async fn get_ekyc_session(&self, session_hash: &str) -> Result<Value> {
        let session_hash = segment(session_hash);
        self.t
            .call(
                Method::GET,
                &format!("/vneidekyc/ekyc/session/{session_hash}"),
                None,
                &[],
            )
            .await
    }

    /// List client sessions.
    ///
    /// `GET /vneidekyc/ekyc/list/{client_id}`
    pub async fn list_client_sessions(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/vneidekyc/ekyc/list/{client_id}"),
                None,
                &[],
            )
            .await
    }

    /// Upload file.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/upload`
    pub async fn upload_file(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let session_hash = segment(session_hash);
        self.t
            .call(
                Method::POST,
                &format!("/vneidekyc/ekyc/{session_hash}/upload"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Submit eKYC.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/submit`
    pub async fn submit_ekyc(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let session_hash = segment(session_hash);
        self.t
            .call(
                Method::POST,
                &format!("/vneidekyc/ekyc/{session_hash}/submit"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Cancel session.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/cancel`
    pub async fn cancel_session(&self, session_hash: &str) -> Result<Value> {
        let session_hash = segment(session_hash);
        self.t
            .call(
                Method::POST,
                &format!("/vneidekyc/ekyc/{session_hash}/cancel"),
                None,
                &[],
            )
            .await
    }

    /// Accept eKYC.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/accept`
    pub async fn accept_ekyc(&self, session_hash: &str) -> Result<Value> {
        let session_hash = segment(session_hash);
        self.t
            .call(
                Method::POST,
                &format!("/vneidekyc/ekyc/{session_hash}/accept"),
                None,
                &[],
            )
            .await
    }

    /// Reject eKYC.
    ///
    /// `POST /vneidekyc/ekyc/{session_hash}/reject`
    pub async fn reject_ekyc(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let session_hash = segment(session_hash);
        self.t
            .call(
                Method::POST,
                &format!("/vneidekyc/ekyc/{session_hash}/reject"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Lookup organization.
    ///
    /// `POST /vneidekyc/org/lookup`
    pub async fn lookup_organization(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/vneidekyc/org/lookup",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Start org verification.
    ///
    /// `POST /vneidekyc/org/start`
    pub async fn start_org_verification(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/vneidekyc/org/start",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get organization.
    ///
    /// `GET /vneidekyc/org/{org_hash}`
    pub async fn get_organization(&self, org_hash: &str) -> Result<Value> {
        let org_hash = segment(org_hash);
        self.t
            .call(
                Method::GET,
                &format!("/vneidekyc/org/{org_hash}"),
                None,
                &[],
            )
            .await
    }

    /// Accept organization.
    ///
    /// `POST /vneidekyc/org/{org_hash}/accept`
    pub async fn accept_organization(&self, org_hash: &str) -> Result<Value> {
        let org_hash = segment(org_hash);
        self.t
            .call(
                Method::POST,
                &format!("/vneidekyc/org/{org_hash}/accept"),
                None,
                &[],
            )
            .await
    }

    /// Reject organization.
    ///
    /// `POST /vneidekyc/org/{org_hash}/reject`
    pub async fn reject_organization(
        &self,
        org_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let org_hash = segment(org_hash);
        self.t
            .call(
                Method::POST,
                &format!("/vneidekyc/org/{org_hash}/reject"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Upload signed PDF.
    ///
    /// `POST /vneidekyc/pdf/upload`
    pub async fn upload_signed_pdf(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/vneidekyc/pdf/upload",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get signed PDF.
    ///
    /// `GET /vneidekyc/pdf/{pdf_hash}`
    pub async fn get_signed_pdf(&self, pdf_hash: &str) -> Result<Value> {
        let pdf_hash = segment(pdf_hash);
        self.t
            .call(
                Method::GET,
                &format!("/vneidekyc/pdf/{pdf_hash}"),
                None,
                &[],
            )
            .await
    }

    /// Get client status.
    ///
    /// `GET /vneidekyc/client/{client_id}/status`
    pub async fn get_client_status(&self, client_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/vneidekyc/client/{client_id}/status"),
                None,
                &[],
            )
            .await
    }
}
