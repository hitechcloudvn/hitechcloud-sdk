// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Blocking wrappers of the endpoint groups (feature `blocking`).

#![allow(missing_docs)]

use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;
use tokio::runtime::Runtime;

use crate::Result;

/// Blocking: Affiliate: affiliate program management.
#[derive(Clone)]
pub struct AffiliateResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::AffiliateResource,
}

impl AffiliateResource {
    /// Get affiliate summary. `GET /affiliates/summary`
    pub fn get_summary(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_summary())
    }

    /// List campaigns. `GET /affiliates/campaigns`
    pub fn list_campaigns(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_campaigns())
    }

    /// List commissions. `GET /affiliates/commissions`
    pub fn list_commissions(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_commissions(params))
    }

    /// List payouts. `GET /affiliates/payouts`
    pub fn list_payouts(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_payouts())
    }

    /// List vouchers. `GET /affiliates/vouchers`
    pub fn list_vouchers(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_vouchers())
    }

    /// List commission plans. `GET /affiliates/commissionplans`
    pub fn list_commission_plans(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_commission_plans())
    }
}

/// Blocking: AffiliatesAdvanced: advanced affiliate management with client_id.
#[derive(Clone)]
pub struct AffiliatesAdvancedResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::AffiliatesAdvancedResource,
}

impl AffiliatesAdvancedResource {
    /// Get affiliate info. `GET /affiliates_adv/{client_id}/info`
    pub fn get_info(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_info(client_id))
    }

    /// Get stats. `GET /affiliates_adv/{client_id}/stats`
    pub fn get_stats(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_stats(client_id))
    }

    /// Get commission plans. `GET /affiliates_adv/{client_id}/commission-plans`
    pub fn get_commission_plans(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_commission_plans(client_id))
    }

    /// Get vouchers. `GET /affiliates_adv/{client_id}/vouchers`
    pub fn get_vouchers(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_vouchers(client_id))
    }

    /// Get commissions. `GET /affiliates_adv/{client_id}/commissions`
    pub fn get_commissions(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_commissions(client_id))
    }

    /// Get referrals. `GET /affiliates_adv/{client_id}/referrals`
    pub fn get_referrals(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_referrals(client_id))
    }

    /// Get payouts. `GET /affiliates_adv/{client_id}/payouts`
    pub fn get_payouts(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_payouts(client_id))
    }

    /// Get campaigns. `GET /affiliates_adv/{client_id}/campaigns`
    pub fn get_campaigns(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_campaigns(client_id))
    }

    /// Get audit log. `GET /affiliates_adv/{client_id}/audit`
    pub fn get_audit(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_audit(client_id))
    }

    /// Activate affiliate. `POST /affiliates_adv/{client_id}/activate`
    pub fn activate(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.activate(client_id))
    }

    /// Set commission plan. `POST /affiliates_adv/{client_id}/commission-plan/{commission_id}`
    pub fn set_commission_plan(&self, client_id: i64, commission_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_commission_plan(client_id, commission_id))
    }

    /// Generate voucher. `POST /affiliates_adv/{client_id}/vouchers/{plan_id}`
    pub fn generate_voucher(&self, client_id: i64, plan_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.generate_voucher(client_id, plan_id))
    }

    /// Delete voucher. `DELETE /affiliates_adv/{client_id}/vouchers/{voucher_id}`
    pub fn delete_voucher(&self, client_id: i64, voucher_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_voucher(client_id, voucher_id))
    }

    /// Set landing page. `POST /affiliates_adv/{client_id}/landing-page`
    pub fn set_landing_page(
        &self,
        client_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_landing_page(client_id, data))
    }
}

/// Blocking: HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters.
#[derive(Clone)]
pub struct AiFactoryResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::AiFactoryResource,
}

impl AiFactoryResource {
    /// List templates. `GET /service/{service_id}/templates`
    pub fn list_templates(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_templates(service_id))
    }

    /// Save template. `POST /service/{service_id}/templates`
    pub fn save_template(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.save_template(service_id, data))
    }

    /// Get provisioning mode. `GET /service/{service_id}/hitechcloud/mode`
    pub fn get_provisioning_mode(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_provisioning_mode(service_id))
    }

    /// Get JSON examples. `GET /service/{service_id}/hitechcloud/examples`
    pub fn get_json_examples(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_json_examples(service_id))
    }

    /// Get API schema. `GET /service/{service_id}/hitechcloud/schema`
    pub fn get_api_schema(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_api_schema(service_id))
    }

    /// List featured templates. `GET /service/{service_id}/templates/featured`
    pub fn list_featured_templates(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.list_featured_templates(service_id))
    }

    /// Get template. `GET /service/{service_id}/templates/{template_id}`
    pub fn get_template(&self, service_id: i64, template_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_template(service_id, template_id))
    }

    /// Update template. `POST /service/{service_id}/templates/{template_id}/update`
    pub fn update_template(
        &self,
        service_id: i64,
        template_id: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.update_template(service_id, template_id, data))
    }

    /// Delete template. `POST /service/{service_id}/templates/{template_id}/delete`
    pub fn delete_template(&self, service_id: i64, template_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_template(service_id, template_id))
    }

    /// List instances. `GET /service/{service_id}/instances`
    pub fn list_instances(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_instances(service_id))
    }

    /// Create instance. `POST /service/{service_id}/instances`
    pub fn create_instance(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_instance(service_id, data))
    }

    /// List instance types. `GET /service/{service_id}/instances/types`
    pub fn list_instance_types(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_instance_types(service_id))
    }

    /// Get instance. `GET /service/{service_id}/instances/{instance_id}`
    pub fn get_instance(&self, service_id: i64, instance_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_instance(service_id, instance_id))
    }

    /// Update instance. `POST /service/{service_id}/instances/{instance_id}/update`
    pub fn update_instance(
        &self,
        service_id: i64,
        instance_id: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.update_instance(service_id, instance_id, data))
    }

    /// Restart instance. `POST /service/{service_id}/instances/{instance_id}/restart`
    pub fn restart_instance(&self, service_id: i64, instance_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.restart_instance(service_id, instance_id))
    }

    /// Delete instance. `POST /service/{service_id}/instances/{instance_id}/delete`
    pub fn delete_instance(&self, service_id: i64, instance_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_instance(service_id, instance_id))
    }

    /// Get service instance. `GET /service/{service_id}/instance`
    pub fn get_service_instance(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_service_instance(service_id))
    }

    /// Sync service instance. `POST /service/{service_id}/instance/sync`
    pub fn sync_service_instance(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.sync_service_instance(service_id))
    }

    /// Restart service instance. `POST /service/{service_id}/instance/restart`
    pub fn restart_service_instance(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.restart_service_instance(service_id))
    }

    /// Update service instance. `POST /service/{service_id}/instance/update`
    pub fn update_service_instance(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.update_service_instance(service_id, data))
    }

    /// List SSH keys. `GET /service/{service_id}/sshkeys`
    pub fn list_ssh_keys(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_ssh_keys(service_id))
    }

    /// Add SSH key. `POST /service/{service_id}/sshkeys`
    pub fn add_ssh_key(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.add_ssh_key(service_id, data))
    }

    /// Get SSH key. `GET /service/{service_id}/sshkeys/{key_id}`
    pub fn get_ssh_key(&self, service_id: i64, key_id: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_ssh_key(service_id, key_id))
    }

    /// Delete SSH key. `POST /service/{service_id}/sshkeys/{key_id}/delete`
    pub fn delete_ssh_key(&self, service_id: i64, key_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_ssh_key(service_id, key_id))
    }

    /// Set default SSH key. `POST /service/{service_id}/sshkeys/{key_id}/setdefault`
    pub fn set_default_ssh_key(&self, service_id: i64, key_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_default_ssh_key(service_id, key_id))
    }

    /// List volumes. `GET /service/{service_id}/volumes`
    pub fn list_volumes(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_volumes(service_id))
    }

    /// Create volume. `POST /service/{service_id}/volumes`
    pub fn create_volume(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.create_volume(service_id, data))
    }

    /// List volume types. `GET /service/{service_id}/volumes/types`
    pub fn list_volume_types(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_volume_types(service_id))
    }

    /// Get volume. `GET /service/{service_id}/volumes/{volume_id}`
    pub fn get_volume(&self, service_id: i64, volume_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_volume(service_id, volume_id))
    }

    /// Delete volume. `POST /service/{service_id}/volumes/{volume_id}/delete`
    pub fn delete_volume(&self, service_id: i64, volume_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_volume(service_id, volume_id))
    }

    /// List clusters. `GET /service/{service_id}/clusters`
    pub fn list_clusters(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_clusters(service_id))
    }

    /// Create cluster. `POST /service/{service_id}/clusters`
    pub fn create_cluster(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_cluster(service_id, data))
    }

    /// List cluster types. `GET /service/{service_id}/clusters/types`
    pub fn list_cluster_types(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_cluster_types(service_id))
    }

    /// Get service cluster. `GET /service/{service_id}/cluster`
    pub fn get_service_cluster(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_service_cluster(service_id))
    }

    /// Get cluster. `GET /service/{service_id}/clusters/{cluster_id}`
    pub fn get_cluster(&self, service_id: i64, cluster_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_cluster(service_id, cluster_id))
    }

    /// Delete cluster. `POST /service/{service_id}/clusters/{cluster_id}/delete`
    pub fn delete_cluster(&self, service_id: i64, cluster_id: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_cluster(service_id, cluster_id))
    }
}

/// Blocking: Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power.
#[derive(Clone)]
pub struct BareMetalResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::BareMetalResource,
}

impl BareMetalResource {
    /// Get reinstall templates. `GET /service/{service_id}/reinstall/templates`
    pub fn get_reinstall_templates(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_reinstall_templates(service_id))
    }

    /// Cancel diagnostics. `POST /service/{service_id}/diag/cancel`
    pub fn cancel_diag(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.cancel_diag(service_id))
    }

    /// Get diag templates. `GET /service/{service_id}/diag/templates`
    pub fn get_diag_templates(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_diag_templates(service_id))
    }

    /// Get diagnostics. `GET /service/{service_id}/diag`
    pub fn get_diag(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_diag(service_id))
    }

    /// Run diagnostics. `POST /service/{service_id}/diag`
    pub fn run_diag(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.run_diag(service_id, data))
    }

    /// Get rescue templates. `GET /service/{service_id}/rescue/templates`
    pub fn get_rescue_templates(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_rescue_templates(service_id))
    }

    /// Get rescue mode. `GET /service/{service_id}/rescue`
    pub fn get_rescue(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_rescue(service_id))
    }

    /// Start rescue mode. `POST /service/{service_id}/rescue`
    pub fn start_rescue(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.start_rescue(service_id, data))
    }

    /// Cancel rescue mode. `POST /service/{service_id}/rescue/cancel`
    pub fn cancel_rescue(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.cancel_rescue(service_id))
    }

    /// Get server info. `GET /service/{service_id}/info`
    pub fn get_info(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_info(service_id))
    }

    /// Set hostname. `POST /service/{service_id}/hostname`
    pub fn set_hostname(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_hostname(service_id, data))
    }

    /// List IPs. `GET /service/{service_id}/ips`
    pub fn list_ips(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_ips(service_id))
    }

    /// Add IP. `POST /service/{service_id}/ips`
    pub fn add_ip(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.add_ip(service_id, data))
    }

    /// List VLANs. `GET /service/{service_id}/vlans`
    pub fn list_vlans(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_vlans(service_id))
    }

    /// Get IP details. `GET /service/{service_id}/ips/{ip}`
    pub fn get_ip(&self, service_id: i64, ip: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_ip(service_id, ip))
    }

    /// Update IP. `POST /service/{service_id}/ips/{ip}`
    pub fn update_ip(
        &self,
        service_id: i64,
        ip: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.update_ip(service_id, ip, data))
    }

    /// Get reinstall info. `GET /service/{service_id}/reinstall`
    pub fn get_reinstall(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_reinstall(service_id))
    }

    /// Reinstall server. `POST /service/{service_id}/reinstall`
    pub fn reinstall(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.reinstall(service_id, data))
    }

    /// Get server status. `GET /service/{service_id}/status`
    pub fn get_status(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_status(service_id))
    }

    /// Power action. `POST /service/{service_id}/poweron|poweroff|reboot`
    pub fn power_action(&self, service_id: i64, action: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.power_action(service_id, action))
    }

    /// Get server stock. `GET /serverstock`
    pub fn get_server_stock(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.get_server_stock(params))
    }
}

/// Blocking: Billing & Contracts: balance, invoices, payment methods.
#[derive(Clone)]
pub struct BillingResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::BillingResource,
}

impl BillingResource {
    /// Get balance. `GET /balance`
    pub fn get_balance(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_balance())
    }

    /// List invoices. `GET /invoice`
    pub fn list_invoices(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_invoices(params))
    }

    /// Get invoice. `GET /invoice/{invoice_id}`
    pub fn get_invoice(&self, invoice_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_invoice(invoice_id))
    }

    /// Apply credit. `POST /invoice/{invoice_id}/credit`
    pub fn apply_credit(&self, invoice_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.apply_credit(invoice_id, data))
    }

    /// List payments. `GET /payment`
    pub fn list_payments(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_payments(params))
    }

    /// Get payment fees. `GET /payment/fees`
    pub fn get_payment_fees(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_payment_fees())
    }
}

/// Blocking: Cart: shopping cart management.
#[derive(Clone)]
pub struct CartResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::CartResource,
}

impl CartResource {
    /// List categories. `GET /category`
    pub fn list_categories(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_categories())
    }

    /// List products. `GET /category/{category_id}/product`
    pub fn list_products(&self, category_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_products(category_id))
    }

    /// Get product. `GET /order/{product_id}`
    pub fn get_product(&self, product_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_product(product_id))
    }

    /// Configure product. `POST /order/{product_id}`
    pub fn configure_product(
        &self,
        product_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.configure_product(product_id, data))
    }

    /// Checkout. `POST /order`
    pub fn checkout(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.checkout(data))
    }

    /// Get quote. `POST /quote`
    pub fn get_quote(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.get_quote(data))
    }
}

/// Blocking: Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation.
#[derive(Clone)]
pub struct CephS3Resource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::CephS3Resource,
}

impl CephS3Resource {
    /// Get connection info. `GET /service/{service_id}/s3`
    pub fn get_connection_info(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_connection_info(service_id))
    }

    /// Get credentials. `GET /service/{service_id}/s3/credentials`
    pub fn get_credentials(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_credentials(service_id))
    }

    /// Get usage. `GET /service/{service_id}/s3/usage`
    pub fn get_usage(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_usage(service_id))
    }

    /// Get metrics. `GET /service/{service_id}/s3/metrics`
    pub fn get_metrics(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_metrics(service_id))
    }

    /// List buckets. `GET /service/{service_id}/s3/buckets`
    pub fn list_buckets(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_buckets(service_id))
    }

    /// Create bucket. `POST /service/{service_id}/s3/buckets`
    pub fn create_bucket(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.create_bucket(service_id, data))
    }

    /// Delete bucket. `DELETE /service/{service_id}/s3/buckets/{bucket}`
    pub fn delete_bucket(&self, service_id: i64, bucket: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_bucket(service_id, bucket))
    }

    /// List sub-users. `GET /service/{service_id}/s3/subusers`
    pub fn list_subusers(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_subusers(service_id))
    }

    /// Create sub-user. `POST /service/{service_id}/s3/subusers`
    pub fn create_subuser(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_subuser(service_id, data))
    }

    /// Delete sub-user. `DELETE /service/{service_id}/s3/subusers/{subuser}`
    pub fn delete_subuser(&self, service_id: i64, subuser: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_subuser(service_id, subuser))
    }

    /// Rotate secret key. `POST /service/{service_id}/s3/key`
    pub fn rotate_secret_key(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.rotate_secret_key(service_id))
    }
}

/// Blocking: Cloud GPU: GPU instance management.
#[derive(Clone)]
pub struct CloudGpuResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::CloudGpuResource,
}

impl CloudGpuResource {
    /// Reboot VM. `PUT /service/{service_id}/vms/reboot`
    pub fn reboot(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.reboot(service_id, data))
    }

    /// Stop VM. `PUT /service/{service_id}/vms/stop`
    pub fn stop(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.stop(service_id, data))
    }

    /// Start VM. `PUT /service/{service_id}/vms/start`
    pub fn start(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.start(service_id, data))
    }

    /// Get firewall rules. `GET /service/{service_id}/vms/firewall`
    pub fn get_firewall(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_firewall(service_id))
    }

    /// Create firewall rule. `POST /service/{service_id}/vms/firewall`
    pub fn create_firewall_rule(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_firewall_rule(service_id, data))
    }

    /// Delete firewall rule. `DELETE /service/{service_id}/vms/firewall/{position}`
    pub fn delete_firewall_rule(&self, service_id: i64, position: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_firewall_rule(service_id, position))
    }
}

/// Blocking: Cloud Instance: full VM lifecycle management.
#[derive(Clone)]
pub struct CloudInstanceResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::CloudInstanceResource,
}

impl CloudInstanceResource {
    /// List VMs. `GET /service/{service_id}/vms`
    pub fn list(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list(service_id))
    }

    /// Create VM. `POST /service/{service_id}/vms`
    pub fn create(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create(service_id, data))
    }

    /// Get VM. `GET /service/{service_id}/vms/{vm_id}`
    pub fn get(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get(service_id, vm_id))
    }

    /// Delete VM. `DELETE /service/{service_id}/vms/{vm_id}`
    pub fn delete(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.delete(service_id, vm_id))
    }

    /// Update VM. `PUT /service/{service_id}/vms/{vm_id}`
    pub fn update(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.update(service_id, vm_id, data))
    }

    /// Stop VM. `POST /service/{service_id}/vms/{vm_id}/stop`
    pub fn stop(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.stop(service_id, vm_id))
    }

    /// Start VM. `POST /service/{service_id}/vms/{vm_id}/start`
    pub fn start(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.start(service_id, vm_id))
    }

    /// Reboot VM. `POST /service/{service_id}/vms/{vm_id}/reboot`
    pub fn reboot(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.reboot(service_id, vm_id))
    }

    /// Reset password. `POST /service/{service_id}/vms/{vm_id}/resetpwd`
    pub fn reset_password(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.reset_password(service_id, vm_id, data))
    }

    /// Rebuild VM. `POST /service/{service_id}/vms/{vm_id}/rebuild`
    pub fn rebuild(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.rebuild(service_id, vm_id, data))
    }

    /// List VM IPs. `GET /service/{service_id}/vms/{vm_id}/ips`
    pub fn list_ips(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_ips(service_id, vm_id))
    }

    /// Add IP. `POST /service/{service_id}/vms/{vm_id}/ips`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn add_ip(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.add_ip(service_id, vm_id, data))
    }

    /// List interfaces. `GET /service/{service_id}/vms/{vm_id}/interfaces`
    pub fn list_interfaces(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.list_interfaces(service_id, vm_id))
    }

    /// Get CPU usage. `GET /service/{service_id}/vms/{vm_id}/usage/cpu`
    pub fn get_cpu_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_cpu_usage(service_id, vm_id))
    }

    /// Get network usage. `GET /service/{service_id}/vms/{vm_id}/usage/net`
    pub fn get_net_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_net_usage(service_id, vm_id))
    }

    /// Get disk usage. `GET /service/{service_id}/vms/{vm_id}/usage/disk`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_disk_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_disk_usage(service_id, vm_id))
    }

    /// List storage. `GET /service/{service_id}/vms/{vm_id}/storage`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn list_storage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_storage(service_id, vm_id))
    }

    /// Resize storage. `PUT /service/{service_id}/vms/{vm_id}/storage/{disk_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn resize_storage(
        &self,
        service_id: i64,
        vm_id: i64,
        disk_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.resize_storage(service_id, vm_id, disk_id, data))
    }

    /// List images. `GET /service/{service_id}/images`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn list_images(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_images(service_id))
    }

    /// Create image. `POST /service/{service_id}/images`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn create_image(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_image(service_id, data))
    }

    /// Get interface IPs. `GET /service/{service_id}/vms/{vm_id}/ips?iface={iface}`
    pub fn get_interface_ips(&self, service_id: i64, vm_id: i64, iface: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_interface_ips(service_id, vm_id, iface))
    }

    /// Delete IP. `DELETE /service/{service_id}/vms/{vm_id}/ips/{ip_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn delete_ip(&self, service_id: i64, vm_id: i64, ip_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_ip(service_id, vm_id, ip_id))
    }

    /// Get rDNS. `GET /service/{service_id}/vms/{vm_id}/rdns`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_rdns(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_rdns(service_id, vm_id))
    }

    /// Set rDNS. `POST /service/{service_id}/vms/{vm_id}/rdns`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn set_rdns(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_rdns(service_id, vm_id, data))
    }

    /// Rebuild network. `POST /service/{service_id}/vms/{vm_id}/rebuild_network`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn rebuild_network(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.rebuild_network(service_id, vm_id))
    }
}

/// Blocking: Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces.
#[derive(Clone)]
pub struct CloudServiceResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::CloudServiceResource,
}

impl CloudServiceResource {
    /// Shutdown VM. `POST /service/{service_id}/vms/{vm_id}/shutdown`
    pub fn shutdown(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.shutdown(service_id, vm_id))
    }

    /// Reset VM. `POST /service/{service_id}/vms/{vm_id}/reset`
    pub fn reset(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.reset(service_id, vm_id))
    }

    /// Set hostname. `POST /service/{service_id}/vms/{vm_id}/hostname`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn set_hostname(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_hostname(service_id, vm_id, data))
    }

    /// Get IP pool. `GET /service/{service_id}/vms/{vm_id}/ippool`
    pub fn get_ip_pool(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_ip_pool(service_id, vm_id))
    }

    /// Assign IP. `POST /service/{service_id}/vms/{vm_id}/ippool/{pool}`
    pub fn assign_ip(&self, service_id: i64, vm_id: i64, pool: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.assign_ip(service_id, vm_id, pool))
    }

    /// List networks. `GET /service/{service_id}/networks`
    pub fn list_networks(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_networks(service_id))
    }

    /// Create interface. `POST /service/{service_id}/vms/{vm_id}/interfaces`
    pub fn create_interface(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_interface(service_id, vm_id, data))
    }

    /// Get interface. `GET /service/{service_id}/vms/{vm_id}/interfaces/{iface}`
    pub fn get_interface(&self, service_id: i64, vm_id: i64, iface: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_interface(service_id, vm_id, iface))
    }

    /// Update interface. `PUT /service/{service_id}/vms/{vm_id}/interfaces/{iface}`
    pub fn update_interface(
        &self,
        service_id: i64,
        vm_id: i64,
        iface: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.update_interface(service_id, vm_id, iface, data))
    }

    /// Delete interface. `DELETE /service/{service_id}/vms/{vm_id}/interfaces/{iface}`
    pub fn delete_interface(&self, service_id: i64, vm_id: i64, iface: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_interface(service_id, vm_id, iface))
    }
}

/// Blocking: Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE.
#[derive(Clone)]
pub struct CloudVmResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::CloudVmResource,
}

impl CloudVmResource {
    /// Get upgrade options. `GET /service/{service_id}/upgrade`
    pub fn get_upgrade(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_upgrade(service_id))
    }

    /// Upgrade VM. `POST /service/{service_id}/upgrade`
    pub fn upgrade(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.upgrade(service_id, data))
    }

    /// Get resources. `GET /service/{service_id}/resources`
    pub fn get_resources(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_resources(service_id))
    }

    /// Get VM templates. `GET /service/{service_id}/templates/{vm_id}`
    pub fn get_templates(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_templates(service_id, vm_id))
    }

    /// Get memory usage. `GET /service/{service_id}/vms/{vm_id}/usage/memory`
    pub fn get_memory_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_memory_usage(service_id, vm_id))
    }

    /// List VM images. `GET /service/{service_id}/vms/{vm_id}/images`
    pub fn list_vm_images(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.list_vm_images(service_id, vm_id))
    }

    /// Create VM image. `POST /service/{service_id}/vms/{vm_id}/images`
    pub fn create_vm_image(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_vm_image(service_id, vm_id, data))
    }

    /// Set boot order. `POST /service/{service_id}/vms/{vm_id}/boot`
    pub fn set_boot_order(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_boot_order(service_id, vm_id, data))
    }

    /// Toggle TUN/TAP. `POST /service/{service_id}/vms/{vm_id}/tuntap`
    pub fn toggle_tun_tap(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.toggle_tun_tap(service_id, vm_id, data))
    }
}

/// Blocking: Collocation Services: PDU port management.
#[derive(Clone)]
pub struct CollocationResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::CollocationResource,
}

impl CollocationResource {
    /// List PDU ports. `GET /service/{service_id}/pdu`
    pub fn list_pdu(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_pdu(service_id))
    }

    /// Get PDU port. `GET /service/{service_id}/pdu/{port}`
    pub fn get_pdu_port(&self, service_id: i64, port: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_pdu_port(service_id, port))
    }

    /// Set PDU port state. `POST /service/{service_id}/pdu/{port}`
    pub fn set_pdu_port(
        &self,
        service_id: i64,
        port: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_pdu_port(service_id, port, data))
    }
}

/// Blocking: Contacts: manage account contacts.
#[derive(Clone)]
pub struct ContactsResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::ContactsResource,
}

impl ContactsResource {
    /// List contacts. `GET /contact`
    pub fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list(params))
    }

    /// Create contact. `POST /contact`
    pub fn create(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create(data))
    }

    /// Get contact privileges. `GET /contact/privileges`
    pub fn get_privileges(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_privileges())
    }

    /// Get contact. `GET /contact/{contact_id}`
    pub fn get(&self, contact_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get(contact_id))
    }

    /// Update contact. `PUT /contact/{contact_id}`
    pub fn update(&self, contact_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.update(contact_id, data))
    }
}

/// Blocking: DNS: zones and records management for services.
#[derive(Clone)]
pub struct DnsResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::DnsResource,
}

impl DnsResource {
    /// List DNS zones. `GET /dns`
    pub fn list_zones(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_zones(params))
    }

    /// Create DNS zone. `POST /service/{service_id}/dns`
    pub fn create_zone(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_zone(service_id, data))
    }

    /// Get service DNS zones. `GET /service/{service_id}/dns`
    pub fn get_zones(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_zones(service_id))
    }

    /// Get DNS zone. `GET /service/{service_id}/dns/{zone_id}`
    pub fn get_zone(&self, service_id: i64, zone_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_zone(service_id, zone_id))
    }

    /// Delete DNS zone. `DELETE /service/{service_id}/dns/{zone_id}`
    pub fn delete_zone(&self, service_id: i64, zone_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_zone(service_id, zone_id))
    }

    /// Create record. `POST /service/{service_id}/dns/{zone_id}/records`
    pub fn create_record(
        &self,
        service_id: i64,
        zone_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_record(service_id, zone_id, data))
    }

    /// Update record. `PUT /service/{service_id}/dns/{zone_id}/records/{record_id}`
    pub fn update_record(
        &self,
        service_id: i64,
        zone_id: i64,
        record_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(
            self.inner
                .update_record(service_id, zone_id, record_id, data),
        )
    }

    /// Delete record. `DELETE /service/{service_id}/dns/{zone_id}/records/{record_id}`
    pub fn delete_record(&self, service_id: i64, zone_id: i64, record_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_record(service_id, zone_id, record_id))
    }
}

/// Blocking: DNS Manage: domain DNS records, DNSSEC, nameserver registration.
#[derive(Clone)]
pub struct DnsManageResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::DnsManageResource,
}

impl DnsManageResource {
    /// Register nameservers. `POST /domain/{domain_id}/reg`
    pub fn register_nameservers(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.register_nameservers(domain_id, data))
    }

    /// Get DNS records. `GET /domain/{domain_id}/dns`
    pub fn get_records(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_records(domain_id))
    }

    /// Create DNS record. `POST /domain/{domain_id}/dns`
    pub fn create_record(&self, domain_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_record(domain_id, data))
    }

    /// Update DNS record. `PUT /domain/{domain_id}/dns/{index}`
    pub fn update_record(
        &self,
        domain_id: i64,
        index: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.update_record(domain_id, index, data))
    }

    /// Delete DNS record. `DELETE /domain/{domain_id}/dns/{index}`
    pub fn delete_record(&self, domain_id: i64, index: i64) -> Result<Value> {
        self.rt.block_on(self.inner.delete_record(domain_id, index))
    }

    /// Get record types. `GET /domain/{domain_id}/dns/types`
    pub fn get_record_types(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_record_types(domain_id))
    }

    /// Get DNSSEC flags. `GET /domain/{domain_id}/dnssec/flags`
    pub fn get_dnssec_flags(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_dnssec_flags(domain_id))
    }

    /// Get DNSSEC records. `GET /domain/{domain_id}/dnssec`
    pub fn get_dnssec(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_dnssec(domain_id))
    }

    /// Create DNSSEC record. `PUT /domain/{domain_id}/dnssec`
    pub fn create_dnssec(&self, domain_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_dnssec(domain_id, data))
    }

    /// Delete DNSSEC record. `DELETE /domain/{domain_id}/dnssec/{key}`
    pub fn delete_dnssec(&self, domain_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.delete_dnssec(domain_id, data))
    }
}

/// Blocking: Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding.
#[derive(Clone)]
pub struct DomainsResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::DomainsResource,
}

impl DomainsResource {
    /// WHOIS lookup. `GET /whois/{domain}`
    pub fn whois(&self, domain: &str) -> Result<Value> {
        self.rt.block_on(self.inner.whois(domain))
    }

    /// List domains. `GET /domain`
    pub fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list(params))
    }

    /// Get domain. `GET /domain/{domain_id}`
    pub fn get(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get(domain_id))
    }

    /// Get domain by name. `GET /domain/name/{name}`
    pub fn get_by_name(&self, name: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_by_name(name))
    }

    /// Get nameservers. `GET /domain/{domain_id}/ns`
    pub fn get_nameservers(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_nameservers(domain_id))
    }

    /// Set nameservers. `PUT /domain/{domain_id}/ns`
    pub fn set_nameservers(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_nameservers(domain_id, data))
    }

    /// Get EPP code. `GET /domain/{domain_id}/epp`
    pub fn get_epp_code(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_epp_code(domain_id))
    }

    /// Sync domain. `POST /domain/{domain_id}/sync`
    pub fn sync(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.sync(domain_id))
    }

    /// Get registrar lock. `GET /domain/{domain_id}/reglock`
    pub fn get_reg_lock(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_reg_lock(domain_id))
    }

    /// Set registrar lock. `PUT /domain/{domain_id}/reglock`
    pub fn set_reg_lock(&self, domain_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_reg_lock(domain_id, data))
    }

    /// Toggle ID protection. `PUT /domain/{domain_id}/idprotection`
    pub fn toggle_id_protection(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.toggle_id_protection(domain_id, data))
    }

    /// Get domain contacts. `GET /domain/{domain_id}/contact`
    pub fn get_contacts(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_contacts(domain_id))
    }

    /// Set domain contacts. `PUT /domain/{domain_id}/contact`
    pub fn set_contacts(&self, domain_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_contacts(domain_id, data))
    }

    /// Get email forwarding. `GET /domain/{domain_id}/emforwarding`
    pub fn get_email_forwarding(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_email_forwarding(domain_id))
    }

    /// Set email forwarding. `PUT /domain/{domain_id}/emforwarding`
    pub fn set_email_forwarding(
        &self,
        domain_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_email_forwarding(domain_id, data))
    }

    /// Check availability. `POST /domain/lookup`
    pub fn check_availability(&self, domain: &str) -> Result<Value> {
        self.rt.block_on(self.inner.check_availability(domain))
    }

    /// List domain orders. `GET /domain/order`
    pub fn list_orders(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_orders(params))
    }

    /// Create domain order. `POST /domain/order`
    pub fn create_order(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_order(data))
    }

    /// Get order form. `GET /domain/order/{order_id}/form`
    pub fn get_order_form(&self, order_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_order_form(order_id))
    }

    /// Renew domain. `POST /domain/{domain_id}/renew`
    pub fn renew(&self, domain_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.renew(domain_id, data))
    }

    /// WHOIS lookup v2. `GET /whoislookup/{domain}`
    pub fn whois_lookup(&self, domain: &str) -> Result<Value> {
        self.rt.block_on(self.inner.whois_lookup(domain))
    }

    /// Get domain documents. `GET /domain/{domain_id}/documents`
    pub fn get_documents(&self, domain_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_documents(domain_id))
    }
}

/// Blocking: EmailMfaV2: email-based MFA management.
#[derive(Clone)]
pub struct EmailMfaV2Resource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::EmailMfaV2Resource,
}

impl EmailMfaV2Resource {
    /// Get MFA status. `GET /email_mfa_v2/status/{user_type}/{user_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_mfa_status(&self, user_type: &str, user_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_mfa_status(user_type, user_id))
    }

    /// Send code. `POST /email_mfa_v2/send`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn send_code(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.send_code(data))
    }

    /// Verify code. `POST /email_mfa_v2/verify`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn verify_code(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.verify_code(data))
    }

    /// List active codes. `GET /email_mfa_v2/list/{user_type}/{user_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn list_active_codes(&self, user_type: &str, user_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.list_active_codes(user_type, user_id))
    }

    /// Revoke all codes. `POST /email_mfa_v2/revokeall`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn revoke_all_codes(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.revoke_all_codes(data))
    }

    /// Disable MFA. `POST /email_mfa_v2/disable`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn disable_mfa(&self) -> Result<Value> {
        self.rt.block_on(self.inner.disable_mfa())
    }
}

/// Blocking: Hosting Services: reinstall, status, bandwidth, reset.
#[derive(Clone)]
pub struct HostingResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::HostingResource,
}

impl HostingResource {
    /// Get reinstall info. `GET /service/{service_id}/reinstall`
    pub fn get_reinstall(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_reinstall(service_id))
    }

    /// Reinstall. `POST /service/{service_id}/reinstall`
    pub fn reinstall(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.reinstall(service_id, data))
    }

    /// Get status. `GET /service/{service_id}/status`
    pub fn get_status(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_status(service_id))
    }

    /// Get bandwidth graphs. `GET /service/{service_id}/bandwidth`
    pub fn get_bandwidth_graphs(&self, service_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_bandwidth_graphs(service_id))
    }

    /// Get bandwidth. `GET /service/{service_id}/bandwidth`
    pub fn get_bandwidth(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_bandwidth(service_id))
    }

    /// Reset password. `POST /service/{service_id}/reset`
    pub fn reset_password(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.reset_password(service_id))
    }
}

/// Blocking: HiTechCloudIPAM: IP addresses, subnets, reverse DNS.
#[derive(Clone)]
pub struct IpamResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::IpamResource,
}

impl IpamResource {
    /// List IPs. `GET /service/{service_id}/htcipam/ips`
    pub fn list_ips(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_ips(service_id))
    }

    /// List subnets. `GET /service/{service_id}/htcipam/subnets`
    pub fn list_subnets(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_subnets(service_id))
    }

    /// List rDNS. `GET /service/{service_id}/htcipam/rdns`
    pub fn list_rdns(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_rdns(service_id))
    }

    /// Set rDNS. `POST /service/{service_id}/htcipam/rdns`
    pub fn set_rdns(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_rdns(service_id, data))
    }
}

/// Blocking: LocationV2: countries, states, cities lookup.
#[derive(Clone)]
pub struct LocationV2Resource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::LocationV2Resource,
}

impl LocationV2Resource {
    /// List countries. `GET /location_v2/countries`
    pub fn list_countries(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_countries())
    }

    /// List states. `GET /location_v2/{code}/state`
    pub fn list_states(&self, code: &str) -> Result<Value> {
        self.rt.block_on(self.inner.list_states(code))
    }

    /// List cities. `GET /location_v2/state/{state_id}/city`
    pub fn list_cities(&self, state_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_cities(state_id))
    }

    /// Get city. `GET /location_v2/state/city/{name}`
    pub fn get_city(&self, name: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_city(name))
    }
}

/// Blocking: Network Services: IP addresses and reverse DNS for services.
#[derive(Clone)]
pub struct NetworkServicesResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::NetworkServicesResource,
}

impl NetworkServicesResource {
    /// Get IPs. `GET /service/{service_id}/ip`
    pub fn get_ips(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_ips(service_id))
    }

    /// Get rDNS. `GET /service/{service_id}/rdns`
    pub fn get_rdns(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_rdns(service_id))
    }

    /// Set rDNS. `POST /service/{service_id}/rdns`
    pub fn set_rdns(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_rdns(service_id, data))
    }
}

/// Blocking: Notifications: manage notification preferences.
#[derive(Clone)]
pub struct NotificationsResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::NotificationsResource,
}

impl NotificationsResource {
    /// List notifications. `GET /notifications`
    pub fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list(params))
    }

    /// Get new notifications. `GET /notifications/new`
    pub fn get_new(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_new())
    }

    /// Acknowledge notification. `PUT /notifications/{notification_id}/ack`
    pub fn acknowledge(&self, notification_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.acknowledge(notification_id))
    }
}

/// Blocking: Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates.
#[derive(Clone)]
pub struct PartnerResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::PartnerResource,
}

impl PartnerResource {
    /// Get partner info. `GET /partner`
    pub fn get_partner_info(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_partner_info())
    }

    /// Apply. `POST /partner/apply`
    pub fn apply(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.apply(data))
    }

    /// List tiers. `GET /partner/tiers`
    pub fn list_tiers(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_tiers())
    }

    /// Get pricing. `GET /partner/pricing`
    pub fn get_pricing(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_pricing())
    }

    /// List customers. `GET /partner/customers`
    pub fn list_customers(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_customers())
    }

    /// Get earnings. `GET /partner/earnings`
    pub fn get_earnings(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_earnings())
    }

    /// Get wallet. `GET /partner/wallet`
    pub fn get_wallet(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_wallet())
    }

    /// List payouts. `GET /partner/payouts`
    pub fn list_payouts(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_payouts())
    }

    /// Request payout. `POST /partner/payouts`
    pub fn request_payout(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.request_payout(data))
    }

    /// List leads. `GET /partner/leads`
    pub fn list_leads(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_leads())
    }

    /// Create lead. `POST /partner/leads`
    pub fn create_lead(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_lead(data))
    }

    /// Get referral. `GET /partner/referral`
    pub fn get_referral(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_referral())
    }

    /// Get rates. `GET /partner/rates`
    pub fn get_rates(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_rates())
    }
}

/// Blocking: PasskeyV2: passkey-based MFA management.
#[derive(Clone)]
pub struct PasskeyV2Resource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::PasskeyV2Resource,
}

impl PasskeyV2Resource {
    /// Get MFA status. `GET /passkeyv2/status/{user_type}/{user_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_mfa_status(&self, user_type: &str, user_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_mfa_status(user_type, user_id))
    }

    /// List credentials. `GET /passkeyv2/credentials/{user_type}/{user_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn list_credentials(&self, user_type: &str, user_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.list_credentials(user_type, user_id))
    }

    /// Delete credential. `POST /passkeyv2/credentials/{user_type}/{user_id}/delete`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn delete_credential(
        &self,
        user_type: &str,
        user_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.delete_credential(user_type, user_id, data))
    }

    /// Send email OTP. `POST /passkeyv2/email_otp/send`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn send_email_otp(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.send_email_otp(data))
    }

    /// Verify email OTP. `POST /passkeyv2/email_otp/verify`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn verify_email_otp(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.verify_email_otp(data))
    }

    /// Disable MFA. `POST /passkeyv2/disable/{user_type}/{user_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn disable_mfa(&self, user_type: &str, user_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.disable_mfa(user_type, user_id))
    }
}

/// Blocking: HiTechCloudPMG: mail filtering configuration and management.
#[derive(Clone)]
pub struct PmgResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::PmgResource,
}

impl PmgResource {
    /// Get config. `GET /service/{service_id}/htcpmg/config`
    pub fn get_config(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_config(service_id))
    }

    /// Add domain. `POST /service/{service_id}/htcpmg/domains`
    pub fn add_domain(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.add_domain(service_id, data))
    }

    /// Set transport. `POST /service/{service_id}/htcpmg/transport`
    pub fn set_transport(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.set_transport(service_id, data))
    }

    /// Get stats. `GET /service/{service_id}/htcpmg/stats`
    pub fn get_stats(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_stats(service_id))
    }
}

/// Blocking: HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth.
#[derive(Clone)]
pub struct ProxmoxResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::ProxmoxResource,
}

impl ProxmoxResource {
    /// Get status. `GET /service/{service_id}/htcpve/status`
    pub fn get_status(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_status(service_id))
    }

    /// Power action. `POST /service/{service_id}/htcpve/power`
    pub fn power_action(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.power_action(service_id, data))
    }

    /// List VMs. `GET /service/{service_id}/htcpve/vms`
    pub fn list_vms(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_vms(service_id))
    }

    /// List IPs. `GET /service/{service_id}/htcpve/ips`
    pub fn list_ips(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_ips(service_id))
    }

    /// Set rDNS. `POST /service/{service_id}/htcpve/rdns`
    pub fn set_rdns(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_rdns(service_id, data))
    }

    /// List backups. `GET /service/{service_id}/htcpve/backups`
    pub fn list_backups(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_backups(service_id))
    }

    /// Create backup. `POST /service/{service_id}/htcpve/backups`
    pub fn create_backup(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.create_backup(service_id, data))
    }

    /// List snapshots. `GET /service/{service_id}/htcpve/snapshots`
    pub fn list_snapshots(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_snapshots(service_id))
    }

    /// Create snapshot. `POST /service/{service_id}/htcpve/snapshots`
    pub fn create_snapshot(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.create_snapshot(service_id, data))
    }

    /// Get bandwidth usage. `GET /service/{service_id}/htcpve/usage`
    pub fn get_bandwidth_usage(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_bandwidth_usage(service_id))
    }
}

/// Blocking: Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token.
#[derive(Clone)]
pub struct ProxmoxBackupResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::ProxmoxBackupResource,
}

impl ProxmoxBackupResource {
    /// Get connection info. `GET /service/{service_id}/pbs`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_connection_info(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_connection_info(service_id))
    }

    /// Get credentials. `GET /service/{service_id}/pbs/credentials`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_credentials(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_credentials(service_id))
    }

    /// Get usage. `GET /service/{service_id}/pbs/usage`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_usage(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_usage(service_id))
    }

    /// Get metrics. `GET /service/{service_id}/pbs/metrics`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_metrics(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_metrics(service_id))
    }

    /// List snapshots. `GET /service/{service_id}/pbs/snapshots`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn list_snapshots(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_snapshots(service_id))
    }

    /// List groups. `GET /service/{service_id}/pbs/groups`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn list_groups(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_groups(service_id))
    }

    /// Change password. `POST /service/{service_id}/pbs/password`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn change_password(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.change_password(service_id, data))
    }

    /// Rotate token. `POST /service/{service_id}/pbs/token`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn rotate_token(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.rotate_token(service_id))
    }

    /// Revoke token. `DELETE /service/{service_id}/pbs/token`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn revoke_token(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.revoke_token(service_id))
    }
}

/// Blocking: Service Status: list and manage service statuses.
#[derive(Clone)]
pub struct ServiceStatusResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::ServiceStatusResource,
}

impl ServiceStatusResource {
    /// List statuses. `GET /statuses`
    pub fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list(params))
    }

    /// Update status. `PUT /statuses/{status_id}`
    pub fn update(&self, status_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.update(status_id, data))
    }
}

/// Blocking: Services: list, details, cancel, renew, billing cycle.
#[derive(Clone)]
pub struct ServicesResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::ServicesResource,
}

impl ServicesResource {
    /// List services. `GET /service`
    pub fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list(params))
    }

    /// Get service. `GET /service/{service_id}`
    pub fn get(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get(service_id))
    }

    /// Get service methods. `GET /service/{service_id}/methods`
    pub fn get_methods(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_methods(service_id))
    }

    /// Cancel service. `POST /service/{service_id}/cancel`
    pub fn cancel(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.cancel(service_id, data))
    }

    /// Get service label. `GET /service/{service_id}/label`
    pub fn get_label(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_label(service_id))
    }

    /// Set service label. `POST /service/{service_id}/label`
    pub fn set_label(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_label(service_id, data))
    }

    /// Renew service. `POST /service/{service_id}/renew`
    pub fn renew(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.renew(service_id))
    }

    /// Get service cycle. `GET /service/{service_id}/cycle`
    pub fn get_cycle(&self, service_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_cycle(service_id))
    }

    /// Set service cycle. `POST /service/{service_id}/cycle`
    pub fn set_cycle(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.set_cycle(service_id, data))
    }
}

/// Blocking: SSL Certificates: list, order, download certificates.
#[derive(Clone)]
pub struct SslResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::SslResource,
}

impl SslResource {
    /// List certificates. `GET /certificate`
    pub fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list(params))
    }

    /// Get certificate. `GET /certificate/{cert_id}`
    pub fn get(&self, cert_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get(cert_id))
    }

    /// Get certificate CRT. `GET /certificate/{cert_id}/crt`
    pub fn get_crt(&self, cert_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_crt(cert_id))
    }

    /// List SSL orders. `GET /certificate/order`
    pub fn list_orders(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_orders(params))
    }

    /// Create SSL order. `POST /certificate/order`
    pub fn create_order(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_order(data))
    }

    /// Get order software. `GET /certificate/order/{product_id}/software`
    pub fn get_order_software(&self, product_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_order_software(product_id))
    }
}

/// Blocking: Support: tickets, departments, news, knowledgebase.
#[derive(Clone)]
pub struct SupportResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::SupportResource,
}

impl SupportResource {
    /// List tickets. `GET /tickets`
    pub fn list_tickets(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_tickets(params))
    }

    /// Create ticket. `POST /tickets`
    pub fn create_ticket(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.create_ticket(data))
    }

    /// Get ticket. `GET /tickets/{ticket_number}`
    pub fn get_ticket(&self, ticket_number: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_ticket(ticket_number))
    }

    /// Reply to ticket. `POST /tickets/{ticket_number}`
    pub fn reply_ticket(
        &self,
        ticket_number: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.reply_ticket(ticket_number, data))
    }

    /// Get attachment. `GET /ticket/attachment/{file}`
    pub fn get_attachment(&self, file: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_attachment(file))
    }

    /// Open ticket. `PUT /tickets/{ticket_number}/open`
    pub fn open_ticket(&self, ticket_number: &str) -> Result<Value> {
        self.rt.block_on(self.inner.open_ticket(ticket_number))
    }

    /// Close ticket. `PUT /tickets/{ticket_number}/close`
    pub fn close_ticket(&self, ticket_number: &str) -> Result<Value> {
        self.rt.block_on(self.inner.close_ticket(ticket_number))
    }

    /// Get departments. `GET /ticket/departments`
    pub fn get_departments(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_departments())
    }

    /// List news. `GET /news`
    pub fn list_news(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_news(params))
    }

    /// Get news article. `GET /news/{news_id}`
    pub fn get_news(&self, news_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_news(news_id))
    }

    /// List knowledgebase. `GET /knowledgebase`
    pub fn list_knowledgebase(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list_knowledgebase(params))
    }

    /// Get KB category. `GET /knowledgebase/{category_id}`
    pub fn get_knowledgebase_category(&self, category_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_knowledgebase_category(category_id))
    }

    /// Get KB article. `GET /knowledgebase/article/{article_id}`
    pub fn get_knowledgebase_article(&self, article_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_knowledgebase_article(article_id))
    }
}

/// Blocking: URL Shortener: shorten URLs, manage links, stats.
#[derive(Clone)]
pub struct UrlShortenerResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::UrlShortenerResource,
}

impl UrlShortenerResource {
    /// Shorten URL. `POST /url-shortener/shorten`
    pub fn shorten(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.shorten(data))
    }

    /// List links. `GET /url-shortener/links`
    pub fn list_links(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_links())
    }

    /// Get config. `GET /url-shortener/config`
    pub fn get_config(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_config())
    }

    /// Get stats. `GET /url-shortener/stats`
    pub fn get_stats(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_stats())
    }

    /// Get link. `GET /url-shortener/links/{link_id}`
    pub fn get_link(&self, link_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_link(link_id))
    }

    /// Delete link. `DELETE /url-shortener/links/{link_id}`
    pub fn delete_link(&self, link_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.delete_link(link_id))
    }
}

/// Blocking: User Profile: view/update account details, logs.
#[derive(Clone)]
pub struct UsersResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::UsersResource,
}

impl UsersResource {
    /// Get user details. `GET /details`
    pub fn get_details(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_details())
    }

    /// Update user details. `PUT /details`
    pub fn update_details(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.update_details(data))
    }

    /// Get user logs. `GET /logs`
    pub fn get_logs(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.get_logs(params))
    }
}

/// Blocking: vCloudStack Public Cloud: rescue, unrescue, console, usage.
#[derive(Clone)]
pub struct VCloudStackResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::VCloudStackResource,
}

impl VCloudStackResource {
    /// Rescue VM. `POST /service/{service_id}/vms/{vm_id}/rescue`
    pub fn rescue(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.rescue(service_id, vm_id))
    }

    /// Unrescue VM. `POST /service/{service_id}/vms/{vm_id}/unrescue`
    pub fn unrescue(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.unrescue(service_id, vm_id))
    }

    /// Get console URL. `GET /service/{service_id}/vms/{vm_id}/console`
    pub fn get_console(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_console(service_id, vm_id))
    }

    /// Get VM usage. `GET /service/{service_id}/vms/{vm_id}/usage`
    pub fn get_usage(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_usage(service_id, vm_id))
    }
}

/// Blocking: VNeIDEKYC: eKYC identity verification and organization verification.
#[derive(Clone)]
pub struct VNeIdeKycResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::VNeIdeKycResource,
}

impl VNeIdeKycResource {
    /// Start personal eKYC. `GET /vneidekyc/ekyc/session`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn start_personal_ekyc(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.start_personal_ekyc(params))
    }

    /// Get eKYC session. `GET /vneidekyc/ekyc/session/{session_hash}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_ekyc_session(&self, session_hash: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_ekyc_session(session_hash))
    }

    /// List client sessions. `GET /vneidekyc/ekyc/list/{client_id}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn list_client_sessions(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.list_client_sessions(client_id))
    }

    /// Upload file. `POST /vneidekyc/ekyc/{session_hash}/upload`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn upload_file(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.upload_file(session_hash, data))
    }

    /// Submit eKYC. `POST /vneidekyc/ekyc/{session_hash}/submit`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn submit_ekyc(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.submit_ekyc(session_hash, data))
    }

    /// Cancel session. `POST /vneidekyc/ekyc/{session_hash}/cancel`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn cancel_session(&self, session_hash: &str) -> Result<Value> {
        self.rt.block_on(self.inner.cancel_session(session_hash))
    }

    /// Accept eKYC. `POST /vneidekyc/ekyc/{session_hash}/accept`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn accept_ekyc(&self, session_hash: &str) -> Result<Value> {
        self.rt.block_on(self.inner.accept_ekyc(session_hash))
    }

    /// Reject eKYC. `POST /vneidekyc/ekyc/{session_hash}/reject`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn reject_ekyc(
        &self,
        session_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt.block_on(self.inner.reject_ekyc(session_hash, data))
    }

    /// Lookup organization. `POST /vneidekyc/org/lookup`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn lookup_organization(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.lookup_organization(data))
    }

    /// Start org verification. `POST /vneidekyc/org/start`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn start_org_verification(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.start_org_verification(data))
    }

    /// Get organization. `GET /vneidekyc/org/{org_hash}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_organization(&self, org_hash: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_organization(org_hash))
    }

    /// Accept organization. `POST /vneidekyc/org/{org_hash}/accept`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn accept_organization(&self, org_hash: &str) -> Result<Value> {
        self.rt.block_on(self.inner.accept_organization(org_hash))
    }

    /// Reject organization. `POST /vneidekyc/org/{org_hash}/reject`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn reject_organization(
        &self,
        org_hash: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.reject_organization(org_hash, data))
    }

    /// Upload signed PDF. `POST /vneidekyc/pdf/upload`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn upload_signed_pdf(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.rt.block_on(self.inner.upload_signed_pdf(data))
    }

    /// Get signed PDF. `GET /vneidekyc/pdf/{pdf_hash}`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_signed_pdf(&self, pdf_hash: &str) -> Result<Value> {
        self.rt.block_on(self.inner.get_signed_pdf(pdf_hash))
    }

    /// Get client status. `GET /vneidekyc/client/{client_id}/status`
    ///
    /// **Deprecated:** not part of the User API; returns [`crate::Error::EndpointNotAvailable`].
    pub fn get_client_status(&self, client_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_client_status(client_id))
    }
}

/// Blocking: Virtualizor: VPS management via Virtualizor panel.
#[derive(Clone)]
pub struct VirtualizorResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::VirtualizorResource,
}

impl VirtualizorResource {
    /// Suspend VM. `POST /service/{service_id}/vms/{vm_id}/suspend`
    pub fn suspend(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.suspend(service_id, vm_id))
    }

    /// Unsuspend VM. `POST /service/{service_id}/vms/{vm_id}/unsuspend`
    pub fn unsuspend(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.unsuspend(service_id, vm_id))
    }

    /// Get rebuild info. `GET /service/{service_id}/vms/{vm_id}/rebuild`
    pub fn get_rebuild_info(&self, service_id: i64, vm_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_rebuild_info(service_id, vm_id))
    }

    /// Add SSH key. `POST /service/{service_id}/vms/{vm_id}/addsshkey`
    pub fn add_ssh_key(
        &self,
        service_id: i64,
        vm_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.add_ssh_key(service_id, vm_id, data))
    }
}

/// Blocking: WillExpired: expiring services and domains management.
#[derive(Clone)]
pub struct WillExpiredResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::WillExpiredResource,
}

impl WillExpiredResource {
    /// List expiring items. `GET /willexpired`
    pub fn list(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.list(params))
    }

    /// Get summary. `GET /willexpired/summary`
    pub fn get_summary(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.get_summary(params))
    }

    /// Get config. `GET /willexpired/config`
    pub fn get_config(&self) -> Result<Value> {
        self.rt.block_on(self.inner.get_config())
    }

    /// List invoices. `GET /willexpired/invoices`
    pub fn list_invoices(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_invoices())
    }

    /// List requests. `GET /willexpired/requests`
    pub fn list_requests(&self) -> Result<Value> {
        self.rt.block_on(self.inner.list_requests())
    }

    /// Export all. `GET /willexpired/export`
    pub fn export_all(&self) -> Result<Value> {
        self.rt.block_on(self.inner.export_all())
    }

    /// Get item. `GET /willexpired/{item_type}/{item_id}`
    pub fn get_item(&self, item_type: &str, item_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.get_item(item_type, item_id))
    }

    /// Renew item. `POST /willexpired/{item_type}/{item_id}/renew`
    pub fn renew(&self, item_type: &str, item_id: i64) -> Result<Value> {
        self.rt.block_on(self.inner.renew(item_type, item_id))
    }

    /// Get auto-renew. `GET /willexpired/{item_type}/{item_id}/autorenew`
    pub fn get_autorenew(&self, item_type: &str, item_id: i64) -> Result<Value> {
        self.rt
            .block_on(self.inner.get_autorenew(item_type, item_id))
    }

    /// Set auto-renew. `PUT /willexpired/{item_type}/{item_id}/autorenew`
    pub fn set_autorenew(
        &self,
        item_type: &str,
        item_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.set_autorenew(item_type, item_id, data))
    }
}
