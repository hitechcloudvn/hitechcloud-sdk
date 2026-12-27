"""Base URL presets and environment variables."""

from __future__ import annotations

import os
import re
from typing import Mapping, Optional

PRESETS: dict[str, str] = {
    "production": "https://api.hitechcloud.vn/api",
    "ote": "https://ote.hitechcloud.vn/api",
    "legacy": "https://api.hitechcloud.vn/api",
    "my": "https://api.hitechcloud.vn/api",
}
PRODUCTION_URL = PRESETS["production"]
OTE_URL = PRESETS["ote"]
LEGACY_URL = PRESETS["legacy"]

ENV_API_URL = "HITECHCLOUD_API_URL"
ENV_TOKEN = "HITECHCLOUD_TOKEN"
ENV_REFRESH_TOKEN = "HITECHCLOUD_REFRESH_TOKEN"
ENV_USERNAME = "HITECHCLOUD_USERNAME"
ENV_PASSWORD = "HITECHCLOUD_PASSWORD"


def resolve_base_url(value: Optional[str] = None, env: Optional[Mapping[str, str]] = None) -> str:
    """Resolve the API base URL.

    Priority: explicit value, ``HITECHCLOUD_API_URL``, then the ``production`` preset.
    A value may be a preset name (production, ote, legacy, my) or an http(s) URL.
    Endpoint paths never carry an ``/api`` prefix; every preset includes it.
    """
    env = os.environ if env is None else env
    raw = (value if value is not None else env.get(ENV_API_URL) or "production").strip()
    if raw.lower() in PRESETS:
        return PRESETS[raw.lower()]
    if not re.match(r"^https?://", raw, re.IGNORECASE):
        raise ValueError(
            f'Invalid HiTechCloud base URL "{raw}": use a preset (production, ote, legacy) or an http(s) URL'
        )
    return raw.rstrip("/")


def from_env(value: Optional[str], name: str, env: Optional[Mapping[str, str]] = None) -> Optional[str]:
    """Return ``value`` or the environment variable ``name``; blank counts as unset."""
    env = os.environ if env is None else env
    candidate = value if value is not None else env.get(name)
    if candidate is None or candidate.strip() == "":
        return None
    return candidate.strip()
