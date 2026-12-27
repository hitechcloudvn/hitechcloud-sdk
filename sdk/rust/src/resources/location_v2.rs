// Code generated from the v2 endpoint list shared by all HiTechCloud SDKs. Do not edit by hand.
//! LocationV2: countries, states, cities lookup.

use std::sync::Arc;

use reqwest::Method;
use serde_json::Value;

use crate::transport::{segment, Transport};
use crate::Result;

/// LocationV2: countries, states, cities lookup (`client.location_v2`).
#[derive(Clone)]
pub struct LocationV2Resource {
    t: Arc<Transport>,
}

impl LocationV2Resource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// List countries.
    ///
    /// `GET /location_v2/countries`
    pub async fn list_countries(&self) -> Result<Value> {
        self.t
            .call(Method::GET, "/location_v2/countries", None, &[])
            .await
    }

    /// List states.
    ///
    /// `GET /location_v2/{code}/state`
    pub async fn list_states(&self, code: &str) -> Result<Value> {
        let code = segment(code);
        self.t
            .call(
                Method::GET,
                &format!("/location_v2/{code}/state"),
                None,
                &[],
            )
            .await
    }

    /// List cities.
    ///
    /// `GET /location_v2/state/{state_id}/city`
    pub async fn list_cities(&self, state_id: i64) -> Result<Value> {
        self.t
            .call(
                Method::GET,
                &format!("/location_v2/state/{state_id}/city"),
                None,
                &[],
            )
            .await
    }

    /// Get city.
    ///
    /// `GET /location_v2/state/city/{name}`
    pub async fn get_city(&self, name: &str) -> Result<Value> {
        let name = segment(name);
        self.t
            .call(
                Method::GET,
                &format!("/location_v2/state/city/{name}"),
                None,
                &[],
            )
            .await
    }
}
