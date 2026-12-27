// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters (`client.ai_factory`).
#[derive(Clone)]
pub struct AiFactoryResource {
    t: Arc<Transport>,
}

impl AiFactoryResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List templates.
    ///
    /// `GET /service/{service_id}/templates`
    pub async fn list_templates(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/templates"),
                None,
                &[],
            )
            .await
    }

    /// Save template.
    ///
    /// `POST /service/{service_id}/templates`
    pub async fn save_template(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/templates"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get provisioning mode.
    ///
    /// `GET /service/{service_id}/hitechcloud/mode`
    pub async fn get_provisioning_mode(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/hitechcloud/mode"),
                None,
                &[],
            )
            .await
    }

    /// Get JSON examples.
    ///
    /// `GET /service/{service_id}/hitechcloud/examples`
    pub async fn get_json_examples(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/hitechcloud/examples"),
                None,
                &[],
            )
            .await
    }

    /// Get API schema.
    ///
    /// `GET /service/{service_id}/hitechcloud/schema`
    pub async fn get_api_schema(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/hitechcloud/schema"),
                None,
                &[],
            )
            .await
    }

    /// List featured templates.
    ///
    /// `GET /service/{service_id}/templates/featured`
    pub async fn list_featured_templates(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/templates/featured"),
                None,
                &[],
            )
            .await
    }

    /// Get template.
    ///
    /// `GET /service/{service_id}/templates/{template_id}`
    pub async fn get_template(&self, service_id: i64, template_id: &str) -> Result<Value> {
        let template_id = segment(template_id);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/templates/{template_id}"),
                None,
                &[],
            )
            .await
    }

    /// Update template.
    ///
    /// `POST /service/{service_id}/templates/{template_id}/update`
    pub async fn update_template(
        &self,
        service_id: i64,
        template_id: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let template_id = segment(template_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/templates/{template_id}/update"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Delete template.
    ///
    /// `POST /service/{service_id}/templates/{template_id}/delete`
    pub async fn delete_template(&self, service_id: i64, template_id: &str) -> Result<Value> {
        let template_id = segment(template_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/templates/{template_id}/delete"),
                None,
                &[],
            )
            .await
    }

    /// List instances.
    ///
    /// `GET /service/{service_id}/instances`
    pub async fn list_instances(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/instances"),
                None,
                &[],
            )
            .await
    }

    /// Create instance.
    ///
    /// `POST /service/{service_id}/instances`
    pub async fn create_instance(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/instances"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List instance types.
    ///
    /// `GET /service/{service_id}/instances/types`
    pub async fn list_instance_types(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/instances/types"),
                None,
                &[],
            )
            .await
    }

    /// Get instance.
    ///
    /// `GET /service/{service_id}/instances/{instance_id}`
    pub async fn get_instance(&self, service_id: i64, instance_id: &str) -> Result<Value> {
        let instance_id = segment(instance_id);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/instances/{instance_id}"),
                None,
                &[],
            )
            .await
    }

    /// Update instance.
    ///
    /// `POST /service/{service_id}/instances/{instance_id}/update`
    pub async fn update_instance(
        &self,
        service_id: i64,
        instance_id: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let instance_id = segment(instance_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/instances/{instance_id}/update"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Restart instance.
    ///
    /// `POST /service/{service_id}/instances/{instance_id}/restart`
    pub async fn restart_instance(&self, service_id: i64, instance_id: &str) -> Result<Value> {
        let instance_id = segment(instance_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/instances/{instance_id}/restart"),
                None,
                &[],
            )
            .await
    }

    /// Delete instance.
    ///
    /// `POST /service/{service_id}/instances/{instance_id}/delete`
    pub async fn delete_instance(&self, service_id: i64, instance_id: &str) -> Result<Value> {
        let instance_id = segment(instance_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/instances/{instance_id}/delete"),
                None,
                &[],
            )
            .await
    }

    /// Get service instance.
    ///
    /// `GET /service/{service_id}/instance`
    pub async fn get_service_instance(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/instance"),
                None,
                &[],
            )
            .await
    }

    /// Sync service instance.
    ///
    /// `POST /service/{service_id}/instance/sync`
    pub async fn sync_service_instance(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/instance/sync"),
                None,
                &[],
            )
            .await
    }

    /// Restart service instance.
    ///
    /// `POST /service/{service_id}/instance/restart`
    pub async fn restart_service_instance(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/instance/restart"),
                None,
                &[],
            )
            .await
    }

    /// Update service instance.
    ///
    /// `POST /service/{service_id}/instance/update`
    pub async fn update_service_instance(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/instance/update"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List SSH keys.
    ///
    /// `GET /service/{service_id}/sshkeys`
    pub async fn list_ssh_keys(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/sshkeys"),
                None,
                &[],
            )
            .await
    }

    /// Add SSH key.
    ///
    /// `POST /service/{service_id}/sshkeys`
    pub async fn add_ssh_key(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/sshkeys"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get SSH key.
    ///
    /// `GET /service/{service_id}/sshkeys/{key_id}`
    pub async fn get_ssh_key(&self, service_id: i64, key_id: &str) -> Result<Value> {
        let key_id = segment(key_id);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/sshkeys/{key_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete SSH key.
    ///
    /// `POST /service/{service_id}/sshkeys/{key_id}/delete`
    pub async fn delete_ssh_key(&self, service_id: i64, key_id: &str) -> Result<Value> {
        let key_id = segment(key_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/sshkeys/{key_id}/delete"),
                None,
                &[],
            )
            .await
    }

    /// Set default SSH key.
    ///
    /// `POST /service/{service_id}/sshkeys/{key_id}/setdefault`
    pub async fn set_default_ssh_key(&self, service_id: i64, key_id: &str) -> Result<Value> {
        let key_id = segment(key_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/sshkeys/{key_id}/setdefault"),
                None,
                &[],
            )
            .await
    }

    /// List volumes.
    ///
    /// `GET /service/{service_id}/volumes`
    pub async fn list_volumes(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/volumes"),
                None,
                &[],
            )
            .await
    }

    /// Create volume.
    ///
    /// `POST /service/{service_id}/volumes`
    pub async fn create_volume(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/volumes"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List volume types.
    ///
    /// `GET /service/{service_id}/volumes/types`
    pub async fn list_volume_types(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/volumes/types"),
                None,
                &[],
            )
            .await
    }

    /// Get volume.
    ///
    /// `GET /service/{service_id}/volumes/{volume_id}`
    pub async fn get_volume(&self, service_id: i64, volume_id: &str) -> Result<Value> {
        let volume_id = segment(volume_id);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/volumes/{volume_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete volume.
    ///
    /// `POST /service/{service_id}/volumes/{volume_id}/delete`
    pub async fn delete_volume(&self, service_id: i64, volume_id: &str) -> Result<Value> {
        let volume_id = segment(volume_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/volumes/{volume_id}/delete"),
                None,
                &[],
            )
            .await
    }

    /// List clusters.
    ///
    /// `GET /service/{service_id}/clusters`
    pub async fn list_clusters(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/clusters"),
                None,
                &[],
            )
            .await
    }

    /// Create cluster.
    ///
    /// `POST /service/{service_id}/clusters`
    pub async fn create_cluster(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/clusters"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List cluster types.
    ///
    /// `GET /service/{service_id}/clusters/types`
    pub async fn list_cluster_types(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/clusters/types"),
                None,
                &[],
            )
            .await
    }

    /// Get service cluster.
    ///
    /// `GET /service/{service_id}/cluster`
    pub async fn get_service_cluster(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/cluster"),
                None,
                &[],
            )
            .await
    }

    /// Get cluster.
    ///
    /// `GET /service/{service_id}/clusters/{cluster_id}`
    pub async fn get_cluster(&self, service_id: i64, cluster_id: &str) -> Result<Value> {
        let cluster_id = segment(cluster_id);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/clusters/{cluster_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete cluster.
    ///
    /// `POST /service/{service_id}/clusters/{cluster_id}/delete`
    pub async fn delete_cluster(&self, service_id: i64, cluster_id: &str) -> Result<Value> {
        let cluster_id = segment(cluster_id);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/clusters/{cluster_id}/delete"),
                None,
                &[],
            )
            .await
    }
}
