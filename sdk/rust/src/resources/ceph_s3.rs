// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation (`client.ceph_s3`).
#[derive(Clone)]
pub struct CephS3Resource {
    t: Arc<Transport>,
}

impl CephS3Resource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get connection info.
    ///
    /// `GET /service/{service_id}/s3`
    pub async fn get_connection_info(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/service/{service_id}/s3"), None, &[])
            .await
    }

    /// Get credentials.
    ///
    /// `GET /service/{service_id}/s3/credentials`
    pub async fn get_credentials(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/s3/credentials"),
                None,
                &[],
            )
            .await
    }

    /// Get usage.
    ///
    /// `GET /service/{service_id}/s3/usage`
    pub async fn get_usage(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/s3/usage"),
                None,
                &[],
            )
            .await
    }

    /// Get metrics.
    ///
    /// `GET /service/{service_id}/s3/metrics`
    pub async fn get_metrics(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/s3/metrics"),
                None,
                &[],
            )
            .await
    }

    /// List buckets.
    ///
    /// `GET /service/{service_id}/s3/buckets`
    pub async fn list_buckets(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/s3/buckets"),
                None,
                &[],
            )
            .await
    }

    /// Create bucket.
    ///
    /// `POST /service/{service_id}/s3/buckets`
    pub async fn create_bucket(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/s3/buckets"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete bucket.
    ///
    /// `DELETE /service/{service_id}/s3/buckets/{bucket}`
    pub async fn delete_bucket(&self, service_id: i64, bucket: &str) -> Result<Value> {
        let bucket = segment(bucket);
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/s3/buckets/{bucket}"),
                None,
                &[],
            )
            .await
    }

    /// List sub-users.
    ///
    /// `GET /service/{service_id}/s3/subusers`
    pub async fn list_subusers(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/s3/subusers"),
                None,
                &[],
            )
            .await
    }

    /// Create sub-user.
    ///
    /// `POST /service/{service_id}/s3/subusers`
    pub async fn create_subuser(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/s3/subusers"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete sub-user.
    ///
    /// `DELETE /service/{service_id}/s3/subusers/{subuser}`
    pub async fn delete_subuser(&self, service_id: i64, subuser: &str) -> Result<Value> {
        let subuser = segment(subuser);
        self.t
            .call(
                Method::DELETE,
                &format!("/service/{service_id}/s3/subusers/{subuser}"),
                None,
                &[],
            )
            .await
    }

    /// Rotate secret key.
    ///
    /// `POST /service/{service_id}/s3/key`
    pub async fn rotate_secret_key(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/s3/key"),
                None,
                &[],
            )
            .await
    }
}
