// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! URL Shortener: shorten URLs, manage links, stats.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// URL Shortener: shorten URLs, manage links, stats (`client.url_shortener`).
#[derive(Clone)]
pub struct UrlShortenerResource {
    t: Arc<Transport>,
}

impl UrlShortenerResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Shorten URL.
    ///
    /// `POST /url-shortener/shorten`
    pub async fn shorten(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/url-shortener/shorten",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// List links.
    ///
    /// `GET /url-shortener/links`
    pub async fn list_links(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/url-shortener/links", None, &[])
            .await
    }

    /// Get config.
    ///
    /// `GET /url-shortener/config`
    pub async fn get_config(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/url-shortener/config", None, &[])
            .await
    }

    /// Get stats.
    ///
    /// `GET /url-shortener/stats`
    pub async fn get_stats(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/url-shortener/stats", None, &[])
            .await
    }

    /// Get link.
    ///
    /// `GET /url-shortener/links/{link_id}`
    pub async fn get_link(&self, link_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/url-shortener/links/{link_id}"),
                None,
                &[],
            )
            .await
    }

    /// Delete link.
    ///
    /// `DELETE /url-shortener/links/{link_id}`
    pub async fn delete_link(&self, link_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::DELETE,
                &format!("/url-shortener/links/{link_id}"),
                None,
                &[],
            )
            .await
    }
}
