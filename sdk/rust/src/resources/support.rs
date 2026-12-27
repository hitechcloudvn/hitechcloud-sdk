// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Support: tickets, departments, news, knowledgebase.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// Support: tickets, departments, news, knowledgebase (`client.support`).
#[derive(Clone)]
pub struct SupportResource {
    t: Arc<Transport>,
}

impl SupportResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List tickets.
    ///
    /// `GET /tickets`
    pub async fn list_tickets(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/tickets", None, params).await
    }

    /// Create ticket.
    ///
    /// `POST /tickets`
    pub async fn create_ticket(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/tickets",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get ticket.
    ///
    /// `GET /tickets/{ticket_number}`
    pub async fn get_ticket(&self, ticket_number: &str) -> Result<Value> {
        let ticket_number = segment(ticket_number);
        self.t
            .call(Method::GET, &format!("/tickets/{ticket_number}"), None, &[])
            .await
    }

    /// Reply to ticket.
    ///
    /// `POST /tickets/{ticket_number}`
    pub async fn reply_ticket(
        &self,
        ticket_number: &str,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        let ticket_number = segment(ticket_number);
        self.t
            .call(
                Method::POST,
                &format!("/tickets/{ticket_number}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get attachment.
    ///
    /// `GET /ticket/attachment/{file}`
    pub async fn get_attachment(&self, file: &str) -> Result<Value> {
        let file = segment(file);
        self.t
            .call(
                Method::GET,
                &format!("/ticket/attachment/{file}"),
                None,
                &[],
            )
            .await
    }

    /// Open ticket.
    ///
    /// `PUT /tickets/{ticket_number}/open`
    pub async fn open_ticket(&self, ticket_number: &str) -> Result<Value> {
        let ticket_number = segment(ticket_number);
        self.t
            .call(
                Method::PUT,
                &format!("/tickets/{ticket_number}/open"),
                None,
                &[],
            )
            .await
    }

    /// Close ticket.
    ///
    /// `PUT /tickets/{ticket_number}/close`
    pub async fn close_ticket(&self, ticket_number: &str) -> Result<Value> {
        let ticket_number = segment(ticket_number);
        self.t
            .call(
                Method::PUT,
                &format!("/tickets/{ticket_number}/close"),
                None,
                &[],
            )
            .await
    }

    /// Get departments.
    ///
    /// `GET /ticket/departments`
    pub async fn get_departments(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/ticket/departments", None, &[])
            .await
    }

    /// List news.
    ///
    /// `GET /news`
    pub async fn list_news(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, "/news", None, params).await
    }

    /// Get news article.
    ///
    /// `GET /news/{news_id}`
    pub async fn get_news(&self, news_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/news/{news_id}"), None, &[])
            .await
    }

    /// List knowledgebase.
    ///
    /// `GET /knowledgebase`
    pub async fn list_knowledgebase(&self, params: &[(&str, &str)]) -> Result<Value> {
        self.t
            .call(Method::GET, "/knowledgebase", None, params)
            .await
    }

    /// Get KB category.
    ///
    /// `GET /knowledgebase/{category_id}`
    pub async fn get_knowledgebase_category(&self, category_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/knowledgebase/{category_id}"),
                None,
                &[],
            )
            .await
    }

    /// Get KB article.
    ///
    /// `GET /knowledgebase/article/{article_id}`
    pub async fn get_knowledgebase_article(&self, article_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/knowledgebase/article/{article_id}"),
                None,
                &[],
            )
            .await
    }
}
