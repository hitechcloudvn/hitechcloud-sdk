"""Base resource class."""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from ..session import Session


class BaseResource:
    """Base class for API resource groups."""

    def __init__(self, http_client: Session) -> None:
        self._http = http_client
