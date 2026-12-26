"""Low-level HTTP transport: timeout, bounded retries, typed errors."""

from __future__ import annotations

import email.utils
import json
import random
import time
from dataclasses import dataclass, field
from typing import Any, Callable, Mapping, Optional, cast

import requests

from ._version import USER_AGENT
from .exceptions import NetworkError, TimeoutError, error_for_response

RETRYABLE_STATUS = frozenset({429, 502, 503, 504})
IDEMPOTENT = frozenset({"GET", "HEAD", "OPTIONS"})
_UNSET: Any = object()


def parse_retry_after(value: Optional[str], now: Optional[float] = None) -> Optional[float]:
    """Parse a Retry-After header (delta seconds or HTTP date) into seconds."""
    if value is None or value.strip() == "":
        return None
    value = value.strip()
    try:
        return max(0.0, float(value))
    except ValueError:
        pass
    try:
        parsed = email.utils.parsedate_to_datetime(value)
    except (TypeError, ValueError):
        return None
    current = time.time() if now is None else now
    return max(0.0, parsed.timestamp() - current)


@dataclass
class RawResponse:
    status: int
    headers: dict[str, str]
    body: Any = field(default=None)


class HTTPClient:
    """HTTP client used by all resources.

    429 is retried for every method; 502/503/504 and network errors only for GET/HEAD/OPTIONS.
    Waits use Retry-After when present, otherwise exponential backoff with jitter.
    """

    def __init__(
        self,
        base_url: str,
        timeout: float = 30,
        max_retries: int = 3,
        max_retry_delay: float = 30,
        base_delay: float = 0.5,
        user_agent: Optional[str] = None,
        session: Optional[requests.Session] = None,
        sleep: Callable[[float], None] = time.sleep,
        rand: Callable[[], float] = random.random,
    ) -> None:
        self.base_url = base_url.rstrip("/")
        self.timeout = timeout
        self.max_retries = max_retries
        self.max_retry_delay = max_retry_delay
        self.base_delay = base_delay
        self._sleep = sleep
        self._rand = rand
        self.token: Optional[str] = None
        self.session = session or requests.Session()
        self.session.headers.update(
            {"Accept": "application/json", "User-Agent": f"{USER_AGENT} {user_agent}" if user_agent else USER_AGENT}
        )

    def set_token(self, token: Optional[str]) -> None:
        self.token = token
        if token:
            self.session.headers["Authorization"] = f"Bearer {token}"
        else:
            self.session.headers.pop("Authorization", None)

    def clear_token(self) -> None:
        self.set_token(None)

    def backoff(self, attempt: int) -> float:
        """Delay before retry ``attempt`` (0-based): exponential, equal jitter, capped."""
        exp = min(self.max_retry_delay, self.base_delay * (2**attempt))
        return exp / 2 + self._rand() * (exp / 2)

    def request_raw(
        self,
        method: str,
        path: str,
        params: Optional[Mapping[str, Any]] = None,
        json_data: Any = None,
        headers: Optional[Mapping[str, str]] = None,
        token: Any = _UNSET,
    ) -> RawResponse:
        """Send a request; never raises for HTTP status codes."""
        method = method.upper()
        url = self.base_url + (path if path.startswith("/") else "/" + path)
        query = {k: v for k, v in (params or {}).items() if v is not None}
        extra: dict[str, Optional[str]] = dict(headers or {})
        if token is not _UNSET:
            # Explicit token for this call; None removes the session Authorization header.
            extra["Authorization"] = f"Bearer {token}" if token else None
        idempotent = method in IDEMPOTENT
        attempt = 0
        while True:
            try:
                response = self.session.request(
                    method,
                    url,
                    params=query or None,
                    json=json_data,
                    headers=cast(Any, extra) or None,  # None values drop session headers
                    timeout=self.timeout,
                )
            except requests.exceptions.Timeout as exc:
                if idempotent and attempt < self.max_retries:
                    self._sleep(self.backoff(attempt))
                    attempt += 1
                    continue
                raise TimeoutError(f"Request timed out after {self.timeout}s: {method} {path}") from exc
            except requests.exceptions.RequestException as exc:
                if idempotent and attempt < self.max_retries:
                    self._sleep(self.backoff(attempt))
                    attempt += 1
                    continue
                raise NetworkError(f"Network error: {method} {path}: {exc}") from exc

            resp_headers = {k.lower(): v for k, v in response.headers.items()}
            status = response.status_code
            if status in RETRYABLE_STATUS and attempt < self.max_retries and (status == 429 or idempotent):
                retry_after = parse_retry_after(resp_headers.get("retry-after"))
                delay = retry_after if retry_after is not None else self.backoff(attempt)
                if delay <= self.max_retry_delay:
                    self._sleep(delay)
                    attempt += 1
                    continue
            return RawResponse(status, resp_headers, _parse_body(response))

    def request(
        self,
        method: str,
        path: str,
        params: Optional[Mapping[str, Any]] = None,
        json_data: Any = None,
        headers: Optional[Mapping[str, str]] = None,
        token: Any = _UNSET,
    ) -> Any:
        return unwrap(self.request_raw(method, path, params=params, json_data=json_data, headers=headers, token=token))

    def close(self) -> None:
        self.session.close()


def _parse_body(response: requests.Response) -> Any:
    text = response.text
    if text == "":
        return None
    try:
        return json.loads(text)
    except ValueError:
        return text


def unwrap(raw: RawResponse) -> Any:
    """Return the decoded body or raise the matching :class:`HiTechCloudError`."""
    if raw.status >= 400:
        reset = parse_retry_after(raw.headers.get("x-ratelimit-reset"))
        retry_after = parse_retry_after(raw.headers.get("retry-after"))
        if retry_after is None and reset is not None and reset <= 86400:
            retry_after = reset
        raise error_for_response(raw.status, raw.body, raw.headers, retry_after)
    if raw.status == 204 or raw.body is None:
        return {}
    if isinstance(raw.body, dict):
        return raw.body
    return {"data": raw.body}
