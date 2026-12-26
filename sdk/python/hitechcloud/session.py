"""Token storage, lazy login, two-factor step and refresh-on-401."""

from __future__ import annotations

import re
import threading
from typing import Any, Callable, Optional

from .exceptions import AuthenticationError, HiTechCloudError, TwoFactorRequiredError
from .http_client import HTTPClient, RawResponse, unwrap

TwoFactorHandler = Callable[[dict], str]

_KEY = re.compile(r"^(mfa|2fa|tfa|twofa|two_?factor|otp|totp)(_?(required|enabled|needed|pending))?$", re.I)
_FLAG = re.compile(r"^(requires?|need|needs)_?(mfa|2fa|tfa|two_?factor|otp|totp)$", re.I)
_TEXT = re.compile(r"(2fa|mfa|tfa|two[ _-]?factor|\botp\b|totp|authenticator|verification code)", re.I)
CHALLENGE_FIELDS = ("mfa_token", "tfa_token", "challenge", "challenge_id", "login_token", "session", "session_id")


def is_two_factor_challenge(raw: RawResponse) -> bool:
    """Heuristic: does this login response ask for a second factor (per the server response)?"""
    body = raw.body if isinstance(raw.body, dict) else {}
    if isinstance(body.get("token"), str) and body["token"]:
        return False
    for key, value in body.items():
        if (_KEY.match(key) or _FLAG.match(key)) and value not in (False, None, 0):
            return True
    messages: list[Any] = []
    for key in ("error", "message", "errors"):
        value = body.get(key)
        messages.extend(value if isinstance(value, list) else [value])
    return any(isinstance(m, str) and _TEXT.search(m) for m in messages)


class Session:
    def __init__(
        self,
        http: HTTPClient,
        token: Optional[str] = None,
        refresh_token: Optional[str] = None,
        username: Optional[str] = None,
        password: Optional[str] = None,
        two_factor_code: Optional[str] = None,
        on_two_factor: Optional[TwoFactorHandler] = None,
    ) -> None:
        self.http = http
        self.http.set_token(token)
        self.refresh_token = refresh_token
        self.username = username
        self.password = password
        self.two_factor_code = two_factor_code
        self.on_two_factor = on_two_factor
        self._lock = threading.RLock()

    @property
    def token(self) -> Optional[str]:
        return self.http.token

    @property
    def uses_personal_token(self) -> bool:
        return bool(self.http.token and self.http.token.startswith("hbuat_"))

    def set_tokens(self, token: Optional[str], refresh_token: Optional[str] = None) -> None:
        self.http.set_token(token)
        self.refresh_token = refresh_token

    def login(
        self,
        username: str,
        password: str,
        code: Optional[str] = None,
        on_two_factor: Optional[TwoFactorHandler] = None,
    ) -> dict:
        with self._lock:
            self.username, self.password = username, password
            first = self.http.request_raw("POST", "/login", json_data={"username": username, "password": password}, token=None)
            raw = first
            if is_two_factor_challenge(first):
                challenge = first.body if isinstance(first.body, dict) else {}
                handler = on_two_factor or self.on_two_factor
                code = code or self.two_factor_code or (handler(challenge) if handler else None)
                if not code:
                    raise TwoFactorRequiredError(
                        "Two-factor authentication required: pass code or on_two_factor",
                        status_code=first.status,
                        body=first.body,
                        headers=first.headers,
                    )
                body: dict[str, Any] = {"username": username, "password": password, "code": code, "mfa": code}
                body.update({f: challenge[f] for f in CHALLENGE_FIELDS if f in challenge})
                raw = self.http.request_raw("POST", "/login", json_data=body, token=None)
            return self._store(unwrap(raw))

    def _store(self, result: dict) -> dict:
        token = result.get("token")
        if not isinstance(token, str) or not token:
            raise AuthenticationError("Response did not contain a token", status_code=200, body=result)
        refresh = result.get("refresh") or result.get("refresh_token")
        self.set_tokens(token, refresh if isinstance(refresh, str) else None)
        return result

    def refresh(self) -> dict:
        """Exchange the refresh token for a new token pair (POST /token)."""
        with self._lock:
            if not self.refresh_token:
                raise AuthenticationError("No refresh token available", status_code=401)
            rt = self.refresh_token
            result = self.http.request("POST", "/token", params={"refresh_token": rt}, json_data={"refresh_token": rt}, token=None)
            return self._store(result)

    def logout(self) -> dict:
        try:
            return self.http.request("POST", "/logout")
        finally:
            self.set_tokens(None)

    def _ensure_token(self) -> None:
        if self.http.token or not (self.username and self.password):
            return
        with self._lock:
            if not self.http.token:
                self.login(self.username, self.password)

    def _recover(self, failed_token: Optional[str]) -> bool:
        if self.uses_personal_token:
            return False
        with self._lock:
            if self.http.token and self.http.token != failed_token:
                return True  # another thread already refreshed
            try:
                if self.refresh_token:
                    self.refresh()
                    return True
                if self.username and self.password:
                    self.login(self.username, self.password)
                    return True
            except TwoFactorRequiredError:
                raise
            except HiTechCloudError:
                return False
            return False

    def request(self, method: str, path: str, params: Any = None, json_data: Any = None) -> Any:
        """Authenticated request: lazy login, one refresh + retry on 401."""
        self._ensure_token()
        used = self.http.token
        raw = self.http.request_raw(method, path, params=params, json_data=json_data)
        if raw.status == 401 and self._recover(used):
            raw = self.http.request_raw(method, path, params=params, json_data=json_data)
        return unwrap(raw)

    # Methods used by resources (v1 interface).
    def get(self, path: str, params: Any = None) -> Any:
        return self.request("GET", path, params=params)

    def post(self, path: str, data: Any = None) -> Any:
        return self.request("POST", path, json_data=data)

    def put(self, path: str, data: Any = None) -> Any:
        return self.request("PUT", path, json_data=data)

    def delete(self, path: str, data: Any = None) -> Any:
        return self.request("DELETE", path, json_data=data)
