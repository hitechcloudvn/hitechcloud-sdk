//! Official Rust SDK for the [HiTechCloud User API](https://developers.hitechcloud.vn/user-api).
//!
//! * Base URL presets: `production` (default, `https://api.hitechcloud.vn/api`), `ote`
//!   (`https://ote.hitechcloud.vn/api`), `legacy` / `my` (alias of production).
//! * Environment variables: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN`,
//!   `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME` / `HITECHCLOUD_PASSWORD`.
//! * Personal access tokens (`hbuat_...`, recommended) or JWT; lazy password login, one refresh
//!   with `POST /token` on `401`, two-factor step.
//! * Bounded retries: `429` for every method, `502`/`503`/`504` and network errors only for
//!   idempotent methods; `Retry-After` honoured up to 30 s, otherwise exponential backoff with
//!   jitter.
//! * Typed errors ([`Error`], [`ApiError`]) and a [`Paginator`].
//! * A blocking client behind the `blocking` feature.
//!
//! ```no_run
//! use hitechcloud_sdk::HiTechCloud;
//!
//! # async fn run() -> hitechcloud_sdk::Result<()> {
//! let client = HiTechCloud::builder().token("hbuat_...").build()?;
//! let services = client.services.list(&[]).await?;
//! let vms = client.cloud_instance.list(12345).await?;
//! # let _ = (services, vms);
//! # Ok(()) }
//! ```
#![warn(missing_docs)]

#[cfg(feature = "blocking")]
pub mod blocking;
mod client;
mod config;
mod error;
mod pagination;
pub mod resources;
mod transport;

pub use client::HiTechCloud;
pub use config::{
    resolve_base_url, ClientBuilder, TwoFactorHandler, ENV_API_URL, ENV_PASSWORD,
    ENV_REFRESH_TOKEN, ENV_TOKEN, ENV_USERNAME, LEGACY_URL, OTE_URL, PRESETS, PRODUCTION_URL,
    USER_AGENT, VERSION,
};
pub use error::{ApiError, Error, ErrorKind, Result};
pub use pagination::{Paginator, MAX_PAGES};
pub use reqwest::Method;
pub use transport::parse_retry_after;
