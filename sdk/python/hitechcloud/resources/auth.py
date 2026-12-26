"""Account Authentication resource (6 endpoints).

Prefer ``client.login()`` / ``client.logout()``, which also store or clear tokens.
"""

from __future__ import annotations

from typing import Any

from .base import BaseResource


class AuthResource(BaseResource):
    """Account Authentication: login, logout, token refresh, signup, password reset."""

    def login(self, username: str, password: str, **extra: Any) -> dict:
        """POST /login - Obtain a token pair (not stored; see ``client.login``)."""
        return self._http.http.request("POST", "/login", json_data={**extra, "username": username, "password": password}, token=None)

    def logout(self) -> dict:
        """POST /logout - Invalidate the current token."""
        return self._http.post("/logout")

    def refresh_token(self, refresh_token: str) -> dict:
        """POST /token - Exchange a refresh token for a new token pair."""
        return self._http.http.request(
            "POST", "/token", params={"refresh_token": refresh_token}, json_data={"refresh_token": refresh_token}, token=None
        )

    def revoke_token(self) -> dict:
        """POST /revoke - Invalidate the token and the refresh token."""
        return self._http.post("/revoke")

    def password_reset(self, email: str) -> dict:
        """POST /passwordreset - Send a password reset email."""
        return self._http.http.request("POST", "/passwordreset", json_data={"email": email}, token=None)

    def signup(self, email: str, password: str, **kwargs: Any) -> dict:
        """POST /signup - Create an account (first_name, last_name, company, ... as keywords)."""
        return self._http.http.request("POST", "/signup", json_data={"email": email, "password": password, **kwargs}, token=None)
