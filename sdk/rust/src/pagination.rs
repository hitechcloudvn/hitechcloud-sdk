//! Pagination over `?page=N&perpage=M` lists.

use std::sync::Arc;

use reqwest::Method;
use serde_json::Value;

use crate::error::Result;
use crate::transport::Transport;

/// Upper bound of pages fetched by one paginator.
pub const MAX_PAGES: u32 = 100;

/// Walks a paged list such as `GET /tickets`, which returns
/// `{"tickets": [...], "page": {"current": 0, "total": 3}}`. Pages count from 0.
///
/// It stops after the last page reported by `page.total`, on an empty or repeated page, or
/// after [`MAX_PAGES`] pages. Create it with [`HiTechCloud::paginate`](crate::HiTechCloud::paginate).
///
/// ```no_run
/// # async fn run(client: hitechcloud_sdk::HiTechCloud) -> hitechcloud_sdk::Result<()> {
/// let mut pages = client.paginate("/tickets", "tickets").per_page(50);
/// while let Some(items) = pages.next_page().await? {
///     for ticket in items {
///         println!("{}", ticket["subject"]);
///     }
/// }
/// # Ok(()) }
/// ```
#[must_use]
pub struct Paginator {
    t: Arc<Transport>,
    path: String,
    items_key: String,
    params: Vec<(String, String)>,
    page: u32,
    previous: Option<String>,
    done: bool,
}

impl Paginator {
    pub(crate) fn new(t: Arc<Transport>, path: &str, items_key: &str) -> Self {
        Self {
            t,
            path: path.to_string(),
            items_key: items_key.to_string(),
            params: Vec::new(),
            page: 0,
            previous: None,
            done: false,
        }
    }

    /// Page size (`perpage`).
    pub fn per_page(self, size: u32) -> Self {
        self.param("perpage", size.to_string())
    }

    /// Extra query parameter sent with every page.
    pub fn param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let key = key.into();
        self.params.retain(|(k, _)| *k != key);
        self.params.push((key, value.into()));
        self
    }

    /// Fetches the next page; `Ok(None)` when the list is exhausted.
    pub async fn next_page(&mut self) -> Result<Option<Vec<Value>>> {
        if self.done || self.page >= MAX_PAGES {
            return Ok(None);
        }
        let page = self.page.to_string();
        let mut query: Vec<(&str, &str)> = self
            .params
            .iter()
            .filter(|(k, _)| k != "page")
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        query.push(("page", page.as_str()));
        let data = self.t.call(Method::GET, &self.path, None, &query).await?;
        self.page += 1;
        let items = match data.get(&self.items_key) {
            Some(Value::Array(items)) if !items.is_empty() => items.clone(),
            _ => {
                self.done = true;
                return Ok(None);
            }
        };
        let fingerprint = Value::Array(items.clone()).to_string();
        if self.previous.as_deref() == Some(fingerprint.as_str()) {
            self.done = true;
            return Ok(None);
        }
        self.previous = Some(fingerprint);
        if let Some(total) = data.pointer("/page/total").and_then(Value::as_f64) {
            let current = data
                .pointer("/page/current")
                .and_then(Value::as_f64)
                .unwrap_or(f64::from(self.page - 1));
            if current + 1.0 >= total {
                self.done = true;
            }
        }
        Ok(Some(items))
    }

    /// Fetches every remaining page and returns all items.
    pub async fn collect_all(mut self) -> Result<Vec<Value>> {
        let mut all = Vec::new();
        while let Some(items) = self.next_page().await? {
            all.extend(items);
        }
        Ok(all)
    }
}
