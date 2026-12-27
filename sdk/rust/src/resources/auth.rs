//! Account Authentication: login, logout, token refresh, signup.
//!
//! Prefer [`HiTechCloud::login`](crate::HiTechCloud::login) and
//! [`HiTechCloud::logout`](crate::HiTechCloud::logout); these methods store or clear tokens too.

use std::sync::Arc;

use reqwest::Method;
use serde_json::{json, Value};

use crate::transport::Transport;
use crate::Result;

/// Account Authentication: login, logout, token refresh, signup (`client.auth`).
#[derive(Clone)]
pub struct AuthResource {
    t: Arc<Transport>,
}

impl AuthResource {
    pub(crate) fn new(t: Arc<Transport>) -> Self {
        Self { t }
    }

    /// Logs in with email and password and stores the returned token pair. Handles the
    /// two-factor step with the handler set on the builder.
    ///
    /// `POST /login`
    pub async fn login(&self, username: &str, password: &str) -> Result<Value> {
        self.t.login(username, password, None).await
    }

    /// Logs out and clears the stored tokens (even when the call fails).
    ///
    /// `POST /logout`
    pub async fn logout(&self) -> Result<Value> {
        let result = self.t.call(Method::POST, "/logout", None, &[]).await;
        self.t.clear_tokens();
        result
    }

    /// Exchanges the stored refresh token for a new pair (done automatically on `401`).
    ///
    /// `POST /token`
    pub async fn refresh_token(&self) -> Result<Value> {
        self.t.refresh().await
    }

    /// Revokes the current token.
    ///
    /// `POST /revoke`
    pub async fn revoke_token(&self) -> Result<Value> {
        self.t.call(Method::POST, "/revoke", None, &[]).await
    }

    /// Requests a password reset email.
    ///
    /// `POST /passwordreset`
    pub async fn password_reset(&self, email: &str) -> Result<Value> {
        self.t
            .call_anonymous(Method::POST, "/passwordreset", json!({ "email": email }))
            .await
    }

    /// Creates an account.
    ///
    /// `POST /signup`
    pub async fn signup(
        &self,
        email: &str,
        password: &str,
        first_name: &str,
        last_name: &str,
    ) -> Result<Value> {
        let body = json!({
            "email": email,
            "password": password,
            "first_name": first_name,
            "last_name": last_name,
        });
        self.t.call_anonymous(Method::POST, "/signup", body).await
    }
}
