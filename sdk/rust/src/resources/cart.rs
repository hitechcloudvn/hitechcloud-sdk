// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! Cart: shopping cart management.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::transport::Transport;
use crate::Result;

/// Cart: shopping cart management (`client.cart`).
#[derive(Clone)]
pub struct CartResource {
    t: Arc<Transport>,
}

impl CartResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List categories.
    ///
    /// `GET /category`
    pub async fn list_categories(&self) -> Result<Value> {
        self.t.call(Method::GET, "/category", None, &[]).await
    }

    /// List products.
    ///
    /// `GET /category/{category_id}/product`
    pub async fn list_products(&self, category_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/category/{category_id}/product"),
                None,
                &[],
            )
            .await
    }

    /// Get product.
    ///
    /// `GET /order/{product_id}`
    pub async fn get_product(&self, product_id: i64) -> Result<Value> {
        self.t
            .call(Method::GET, &format!("/order/{product_id}"), None, &[])
            .await
    }

    /// Configure product.
    ///
    /// `POST /order/{product_id}`
    pub async fn configure_product(
        &self,
        product_id: i64,
        data: &(impl Serialize + ?Sized),
    ) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                &format!("/order/{product_id}"),
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Checkout.
    ///
    /// `POST /order`
    pub async fn checkout(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/order",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }

    /// Get quote.
    ///
    /// `POST /quote`
    pub async fn get_quote(&self, data: &(impl Serialize + ?Sized)) -> Result<Value> {
        self.t
            .call(
                Method::POST,
                "/quote",
                Some(serde_json::to_value(data)?),
                &[],
            )
            .await
    }
}
