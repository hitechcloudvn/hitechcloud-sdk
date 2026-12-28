"""HiTechCloud SDK exceptions."""

from __future__ import annotations

from typing import Any, Mapping, Optional


def _message_from(body: Any, status: int) -> str:
    if isinstance(body, dict):
        candidate = body.get("error") or body.get("message") or body.get("errors")
        if isinstance(candidate, str) and candidate:
            return candidate
        if isinstance(candidate, list) and candidate:
            return "; ".join(str(item) for item in candidate)
    return f"HTTP {status}" if status else "Request failed"


class HiTechCloudError(Exception):
    """Base exception. ``status`` is 0 when no response was received."""

    def __init__(
        self,
        message: Optional[str] = None,
        status_code: Optional[int] = None,
        errors: Optional[list[Any]] = None,
        body: Any = None,
        headers: Optional[Mapping[str, str]] = None,
    ) -> None:
        self.status_code: int = status_code or 0
        self.body: Any = body
        self.headers: dict[str, str] = dict(headers or {})
        if errors is None:
            raw = body.get("error") if isinstance(body, dict) else None
            errors = raw if isinstance(raw, list) else ([raw] if isinstance(raw, str) else [])
        self.errors: list[Any] = errors
        self.message: str = message or _message_from(body, self.status_code)
        super().__init__(self.message)

    @property
    def status(self) -> int:
        return self.status_code


class AuthenticationError(HiTechCloudError):
    """401 Unauthorized."""


class AuthorizationError(HiTechCloudError):
    """403 Forbidden."""


class NotFoundError(HiTechCloudError):
    """404 Not Found."""


class ValidationError(HiTechCloudError):
    """400 / 422 validation error."""


class ServerError(HiTechCloudError):
    """5xx server error."""


class RateLimitError(HiTechCloudError):
    """429 Too Many Requests. ``retry_after`` is in seconds when known."""

    def __init__(self, message: Optional[str] = None, retry_after: Optional[float] = None, **kwargs: Any) -> None:
        super().__init__(message, **kwargs)
        self.retry_after = retry_after


class NetworkError(HiTechCloudError):
    """Connection failed before a response was received."""


class TimeoutError(NetworkError):  # noqa: A001 - public SDK name
    """The request exceeded the configured timeout."""


class TwoFactorRequiredError(AuthenticationError):
    """The server asked for a second factor and no code was supplied. ``body`` holds the challenge."""


class EndpointNotAvailableError(HiTechCloudError):
    """The SDK method's endpoint is not part of the HiTechCloud User API; no request was sent.

    ``operation`` is the SDK method, ``endpoint`` the old request (e.g. ``"GET service/{id}/pbs"``).
    """

    def __init__(self, operation: str, endpoint: str, hint: str = "") -> None:
        message = f"{operation} is not available in the HiTechCloud User API ({endpoint})"
        if hint:
            message += f"; {hint}"
        super().__init__(message)
        self.operation = operation
        self.endpoint = endpoint


class NotImplementedError(HiTechCloudError):  # noqa: A001 - kept for v1 compatibility
    """501 Not Implemented (e.g. endpoint not available in OTE)."""


ERROR_MAP: dict[int, type[HiTechCloudError]] = {
    400: ValidationError,
    401: AuthenticationError,
    403: AuthorizationError,
    404: NotFoundError,
    422: ValidationError,
    429: RateLimitError,
    501: NotImplementedError,
}


def error_for_response(
    status: int, body: Any, headers: Mapping[str, str], retry_after: Optional[float]
) -> HiTechCloudError:
    cls = ERROR_MAP.get(status) or (ServerError if status >= 500 else HiTechCloudError)
    message = _message_from(body, status)
    if cls is RateLimitError:
        return RateLimitError(message, retry_after=retry_after, status_code=status, body=body, headers=headers)
    return cls(message, status_code=status, body=body, headers=headers)
