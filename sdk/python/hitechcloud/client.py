"""HiTechCloud SDK - main client."""

from __future__ import annotations

import os
from typing import Any, Iterator, Mapping, Optional

from .config import (
    ENV_PASSWORD,
    ENV_REFRESH_TOKEN,
    ENV_TOKEN,
    ENV_USERNAME,
    LEGACY_URL,
    OTE_URL,
    PRODUCTION_URL,
    from_env,
    resolve_base_url,
)
from .http_client import HTTPClient
from .resources.affiliate import AffiliateResource
from .resources.affiliates_advanced import AffiliatesAdvancedResource
from .resources.ai_factory import AiFactoryResource
from .resources.auth import AuthResource
from .resources.bare_metal import BareMetalResource
from .resources.billing import BillingResource
from .resources.cart import CartResource
from .resources.ceph_s3 import CephS3Resource
from .resources.cloud_gpu import CloudGpuResource
from .resources.cloud_instance import CloudInstanceResource
from .resources.cloud_service import CloudServiceResource
from .resources.cloud_vm import CloudVmResource
from .resources.collocation import CollocationResource
from .resources.contacts import ContactsResource
from .resources.dns import DnsResource
from .resources.dns_manage import DnsManageResource
from .resources.domains import DomainsResource
from .resources.email_mfa_v2 import EmailMfaV2Resource
from .resources.hosting import HostingResource
from .resources.ipam import IpamResource
from .resources.location_v2 import LocationV2Resource
from .resources.network_services import NetworkServicesResource
from .resources.notifications import NotificationsResource
from .resources.partner import PartnerResource
from .resources.passkey_v2 import PasskeyV2Resource
from .resources.pmg import PmgResource
from .resources.proxmox import ProxmoxResource
from .resources.proxmox_backup import ProxmoxBackupResource
from .resources.service_status import ServiceStatusResource
from .resources.services import ServicesResource
from .resources.ssl import SSLResource
from .resources.support import SupportResource
from .resources.url_shortener import UrlShortenerResource
from .resources.users import UsersResource
from .resources.vcloudstack import VCloudStackResource
from .resources.virtualizor import VirtualizorResource
from .resources.vneidekyc import VNeIdeKycResource
from .resources.will_expired import WillExpiredResource
from .session import Session, TwoFactorHandler


class HiTechCloud:
    """HiTechCloud User API client.

    Args:
        base_url: Base URL or preset: ``production`` (https://api.hitechcloud.vn/api, default),
            ``ote`` (https://ote.hitechcloud.vn/api) or ``legacy`` (https://api.hitechcloud.vn/api).
            Falls back to ``HITECHCLOUD_API_URL``.
        token: Personal access token ``hbuat_...`` (recommended) or JWT. Falls back to ``HITECHCLOUD_TOKEN``.
        username, password: Email/password login, performed lazily on the first request.
            Fall back to ``HITECHCLOUD_USERNAME`` / ``HITECHCLOUD_PASSWORD`` when no token is set.
        refresh_token: Refresh token from ``POST /login``. Falls back to ``HITECHCLOUD_REFRESH_TOKEN``.
        two_factor_code / on_two_factor: Second factor, if the server asks for one.
        timeout: Request timeout in seconds (default 30).
        max_retries: Retries for 429 (any method) and 502/503/504 or network errors (GET only). Default 3.
        max_retry_delay: Longest single wait in seconds (default 30); longer Retry-After values are not waited for.

    Example::

        client = HiTechCloud(token="hbuat_...")            # or set HITECHCLOUD_TOKEN
        print(client.users.get_details())
    """

    PRODUCTION_URL = PRODUCTION_URL
    OTE_URL = OTE_URL
    LEGACY_URL = LEGACY_URL

    def __init__(
        self,
        base_url: Optional[str] = None,
        username: Optional[str] = None,
        password: Optional[str] = None,
        token: Optional[str] = None,
        timeout: float = 30,
        max_retries: int = 3,
        *,
        refresh_token: Optional[str] = None,
        two_factor_code: Optional[str] = None,
        on_two_factor: Optional[TwoFactorHandler] = None,
        max_retry_delay: float = 30,
        user_agent: Optional[str] = None,
        env: Optional[Mapping[str, str]] = None,
    ) -> None:
        env = os.environ if env is None else env
        self.base_url = resolve_base_url(base_url, env)
        self._http = HTTPClient(
            self.base_url,
            timeout=timeout,
            max_retries=max_retries,
            max_retry_delay=max_retry_delay,
            user_agent=user_agent,
        )
        token = from_env(token, ENV_TOKEN, env)
        use_env_credentials = token is None and username is None
        self._session = Session(
            self._http,
            token=token,
            refresh_token=from_env(refresh_token, ENV_REFRESH_TOKEN, env),
            username=from_env(None, ENV_USERNAME, env) if use_env_credentials else username,
            password=env.get(ENV_PASSWORD) if use_env_credentials else password,
            two_factor_code=two_factor_code,
            on_two_factor=on_two_factor,
        )

        self.auth = AuthResource(self._session)
        self.users = UsersResource(self._session)
        self.services = ServicesResource(self._session)
        self.domains = DomainsResource(self._session)
        self.dns_manage = DnsManageResource(self._session)
        self.dns = DnsResource(self._session)
        self.ssl = SSLResource(self._session)
        self.billing = BillingResource(self._session)
        self.support = SupportResource(self._session)
        self.contacts = ContactsResource(self._session)
        self.cart = CartResource(self._session)
        self.notifications = NotificationsResource(self._session)
        self.affiliate = AffiliateResource(self._session)
        self.cloud_gpu = CloudGpuResource(self._session)
        self.virtualizor = VirtualizorResource(self._session)
        self.cloud_service = CloudServiceResource(self._session)
        self.network_services = NetworkServicesResource(self._session)
        self.service_status = ServiceStatusResource(self._session)
        self.bare_metal = BareMetalResource(self._session)
        self.collocation = CollocationResource(self._session)
        self.vcloudstack = VCloudStackResource(self._session)
        self.hosting = HostingResource(self._session)
        self.location_v2 = LocationV2Resource(self._session)
        self.cloud_instance = CloudInstanceResource(self._session)
        self.cloud_vm = CloudVmResource(self._session)
        self.affiliates_advanced = AffiliatesAdvancedResource(self._session)
        self.ai_factory = AiFactoryResource(self._session)
        self.passkey_v2 = PasskeyV2Resource(self._session)
        self.email_mfa_v2 = EmailMfaV2Resource(self._session)
        self.vneidekyc = VNeIdeKycResource(self._session)
        self.will_expired = WillExpiredResource(self._session)
        self.url_shortener = UrlShortenerResource(self._session)
        self.proxmox_backup = ProxmoxBackupResource(self._session)
        self.ceph_s3 = CephS3Resource(self._session)
        self.pmg = PmgResource(self._session)
        self.proxmox = ProxmoxResource(self._session)
        self.ipam = IpamResource(self._session)
        self.partner = PartnerResource(self._session)

    @property
    def token(self) -> Optional[str]:
        return self._session.token

    @property
    def refresh_token(self) -> Optional[str]:
        return self._session.refresh_token

    def set_token(self, token: Optional[str], refresh_token: Optional[str] = None) -> None:
        """Replace the stored tokens."""
        self._session.set_tokens(token, refresh_token)

    def login(
        self,
        username: str,
        password: str,
        code: Optional[str] = None,
        on_two_factor: Optional[TwoFactorHandler] = None,
    ) -> dict:
        """Log in with email/password (POST /login) and store the token pair."""
        return self._session.login(username, password, code=code, on_two_factor=on_two_factor)

    def refresh(self) -> dict:
        """Refresh the token pair now (POST /token). Done automatically on 401."""
        return self._session.refresh()

    def logout(self) -> dict:
        """Log out (POST /logout) and clear stored tokens."""
        return self._session.logout()

    def request(self, method: str, path: str, params: Any = None, json: Any = None) -> Any:
        """Call any endpoint; ``path`` has no ``/api`` prefix, e.g. ``request("GET", "/details")``."""
        return self._session.request(method, path, params=params, json_data=json)

    def paginate(
        self,
        path: str,
        items_key: str,
        params: Optional[Mapping[str, Any]] = None,
        start_page: int = 0,
        per_page: Optional[int] = None,
        max_pages: int = 100,
    ) -> Iterator[Any]:
        """Yield every item of a paged list (``?page=N&perpage=M``, pages counted from 0).

        Example: ``paginate("/tickets", "tickets", per_page=50)``; ``GET /tickets`` returns
        ``{"tickets": [...], "page": {"current": 0, "total": 3}}``. Stops after the last page
        reported by ``page.total``, on an empty or repeated page, or after ``max_pages``.
        """
        previous: Optional[list] = None
        for page in range(start_page, start_page + max_pages):
            query: dict[str, Any] = {**(params or {}), "page": page}
            if per_page is not None:
                query["perpage"] = per_page
            result = self._session.get(path, query)
            items = result.get(items_key)
            if not isinstance(items, list) or not items or items == previous:
                return
            previous = items
            yield from items
            if per_page is not None and len(items) < per_page:
                return
            info = result.get("page")
            if isinstance(info, dict) and isinstance(info.get("total"), int):
                current = info["current"] if isinstance(info.get("current"), int) else page
                if current + 1 >= info["total"]:
                    return

    def close(self) -> None:
        self._http.close()

    def __repr__(self) -> str:
        return f"HiTechCloud(base_url={self.base_url!r})"

    def __enter__(self) -> "HiTechCloud":
        return self

    def __exit__(self, *args: object) -> None:
        self.close()
