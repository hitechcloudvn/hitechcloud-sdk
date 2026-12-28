"""HiTechCloud User API SDK for Python.

Docs: https://developers.hitechcloud.vn/sdk

Usage::

    from hitechcloud import HiTechCloud

    # Personal access token (recommended); or set HITECHCLOUD_TOKEN
    client = HiTechCloud(token="hbuat_...")
    services = client.services.list()

    # Sandbox (OTE) with the public demo account
    ote = HiTechCloud(base_url="ote", username="demo@ote.hitechcloud.vn", password="ote-demo-2026")
"""

from ._version import __version__
from .client import HiTechCloud
from .config import LEGACY_URL, OTE_URL, PRESETS, PRODUCTION_URL, resolve_base_url
from .exceptions import (
    AuthenticationError,
    AuthorizationError,
    EndpointNotAvailableError,
    HiTechCloudError,
    NetworkError,
    NotFoundError,
    RateLimitError,
    ServerError,
    TimeoutError,
    TwoFactorRequiredError,
    ValidationError,
)

__author__ = "HiTechCloud"
__email__ = "support@hitechcloud.vn"

__all__ = [
    "HiTechCloud",
    "HiTechCloudError",
    "AuthenticationError",
    "AuthorizationError",
    "NotFoundError",
    "RateLimitError",
    "ValidationError",
    "ServerError",
    "NetworkError",
    "TimeoutError",
    "TwoFactorRequiredError",
    "EndpointNotAvailableError",
    "PRESETS",
    "PRODUCTION_URL",
    "OTE_URL",
    "LEGACY_URL",
    "resolve_base_url",
    "__version__",
]
