// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::{Error, Result};

/// Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power (`client.bare_metal`).
#[derive(Clone)]
pub struct BareMetalResource {
    t: Arc<Transport>,
}

impl BareMetalResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Get reinstall templates.
    ///
    /// `GET /service/{service_id}/reinstall/templates`
    pub async fn get_reinstall_templates(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/reinstall/templates"),
                None,
                &[],
            )
            .await
    }

    /// Cancel diagnostics.
    ///
    /// `POST /service/{service_id}/diag/cancel`
    pub async fn cancel_diag(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/diag/cancel"),
                None,
                &[],
            )
            .await
    }

    /// Get diag templates.
    ///
    /// `GET /service/{service_id}/diag/templates`
    pub async fn get_diag_templates(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/diag/templates"),
                None,
                &[],
            )
            .await
    }

    /// Get diagnostics.
    ///
    /// `GET /service/{service_id}/diag`
    pub async fn get_diag(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/diag"),
                None,
                &[],
            )
            .await
    }

    /// Run diagnostics.
    ///
    /// `POST /service/{service_id}/diag`
    pub async fn run_diag(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/diag"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get rescue templates.
    ///
    /// `GET /service/{service_id}/rescue/templates`
    pub async fn get_rescue_templates(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/rescue/templates"),
                None,
                &[],
            )
            .await
    }

    /// Get rescue mode.
    ///
    /// `GET /service/{service_id}/rescue`
    pub async fn get_rescue(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/rescue"),
                None,
                &[],
            )
            .await
    }

    /// Start rescue mode.
    ///
    /// `POST /service/{service_id}/rescue`
    pub async fn start_rescue(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/rescue"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Cancel rescue mode.
    ///
    /// `POST /service/{service_id}/rescue/cancel`
    pub async fn cancel_rescue(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/rescue/cancel"),
                None,
                &[],
            )
            .await
    }

    /// Get server info.
    ///
    /// `GET /service/{service_id}/info`
    pub async fn get_info(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/info"),
                None,
                &[],
            )
            .await
    }

    /// Set hostname.
    ///
    /// `POST /service/{service_id}/hostname`
    pub async fn set_hostname(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/hostname"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List IPs.
    ///
    /// `GET /service/{service_id}/ips`
    pub async fn list_ips(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/ips"),
                None,
                &[],
            )
            .await
    }

    /// Add IP.
    ///
    /// `POST /service/{service_id}/ips`
    pub async fn add_ip(&self, service_id: i64, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/ips"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List VLANs.
    ///
    /// `GET /service/{service_id}/vlans`
    pub async fn list_vlans(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/vlans"),
                None,
                &[],
            )
            .await
    }

    /// Get IP details.
    ///
    /// `GET /service/{service_id}/ips/{ip}`
    pub async fn get_ip(&self, service_id: i64, ip: &str) -> Result<Value> {
        let ip = segment(ip);
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/ips/{ip}"),
                None,
                &[],
            )
            .await
    }

    /// Update IP.
    ///
    /// `POST /service/{service_id}/ips/{ip}`
    pub async fn update_ip(
        &self,
        service_id: i64,
        ip: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let ip = segment(ip);
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/ips/{ip}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get reinstall info.
    ///
    /// `GET /service/{service_id}/reinstall`
    pub async fn get_reinstall(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/reinstall"),
                None,
                &[],
            )
            .await
    }

    /// Reinstall server.
    ///
    /// `POST /service/{service_id}/reinstall`
    pub async fn reinstall(
        &self,
        service_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/reinstall"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get server status.
    ///
    /// `GET /service/{service_id}/status`
    pub async fn get_status(&self, service_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/service/{service_id}/status"),
                None,
                &[],
            )
            .await
    }

    /// Power action.
    ///
    /// `POST /service/{service_id}/poweron|poweroff|reboot`; `action` also accepts on/start,
    /// off/stop/shutdown and restart/reset.
    pub async fn power_action(&self, service_id: i64, action: &str) -> Result<Value> {
        let route = match action.trim().to_ascii_lowercase().as_str() {
            "poweron" | "on" | "start" => "poweron",
            "poweroff" | "off" | "stop" | "shutdown" => "poweroff",
            "reboot" | "restart" | "reset" => "reboot",
            _ => {
                return Err(Error::InvalidArgument(format!(
                    "BareMetal::power_action: unsupported action {action:?} (use poweron, poweroff or reboot)"
                )))
            }
        };
        self.t
            .call(
                Method::POST,
                &format!("/service/{service_id}/{route}"),
                None,
                &[],
            )
            .await
    }

    /// Get server stock.
    ///
    /// `GET /serverstock`
    pub async fn get_server_stock(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/serverstock", None, params).await
    }
}
