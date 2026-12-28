"""Base resource class."""

from __future__ import annotations

from typing import TYPE_CHECKING, NoReturn

from ..exceptions import EndpointNotAvailableError

if TYPE_CHECKING:
    from ..session import Session


class BaseResource:
    """Base class for API resource groups."""

    def __init__(self, http_client: Session) -> None:
        self._http = http_client

    @staticmethod
    def _not_available(operation: str, endpoint: str, hint: str = "") -> NoReturn:
        """Raise for a deprecated method whose endpoint is not in the User API (no request is sent)."""
        raise EndpointNotAvailableError(operation, endpoint, hint)
