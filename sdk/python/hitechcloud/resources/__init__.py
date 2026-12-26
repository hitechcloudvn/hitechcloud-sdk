"""Base resource class and all resource modules"""

from .affiliate import AffiliateResource
from .affiliates_advanced import AffiliatesAdvancedResource
from .ai_factory import AiFactoryResource
from .auth import AuthResource
from .bare_metal import BareMetalResource
from .base import BaseResource
from .billing import BillingResource
from .cart import CartResource
from .ceph_s3 import CephS3Resource
from .cloud_gpu import CloudGpuResource
from .cloud_instance import CloudInstanceResource
from .cloud_service import CloudServiceResource
from .cloud_vm import CloudVmResource
from .collocation import CollocationResource
from .contacts import ContactsResource
from .dns import DnsResource
from .dns_manage import DnsManageResource
from .domains import DomainsResource
from .email_mfa_v2 import EmailMfaV2Resource
from .hosting import HostingResource
from .ipam import IpamResource
from .location_v2 import LocationV2Resource
from .network_services import NetworkServicesResource
from .notifications import NotificationsResource
from .partner import PartnerResource
from .passkey_v2 import PasskeyV2Resource
from .pmg import PmgResource
from .proxmox import ProxmoxResource
from .proxmox_backup import ProxmoxBackupResource
from .service_status import ServiceStatusResource
from .services import ServicesResource
from .ssl import SSLResource
from .support import SupportResource
from .url_shortener import UrlShortenerResource
from .users import UsersResource
from .vcloudstack import VCloudStackResource
from .virtualizor import VirtualizorResource
from .vneidekyc import VNeIdeKycResource
from .will_expired import WillExpiredResource

__all__ = [
    "BaseResource",
    "AuthResource",
    "UsersResource",
    "ServicesResource",
    "DomainsResource",
    "DnsManageResource",
    "DnsResource",
    "SSLResource",
    "BillingResource",
    "SupportResource",
    "ContactsResource",
    "CartResource",
    "NotificationsResource",
    "AffiliateResource",
    "CloudGpuResource",
    "VirtualizorResource",
    "CloudServiceResource",
    "NetworkServicesResource",
    "ServiceStatusResource",
    "BareMetalResource",
    "CollocationResource",
    "VCloudStackResource",
    "HostingResource",
    "LocationV2Resource",
    "CloudInstanceResource",
    "CloudVmResource",
    "AffiliatesAdvancedResource",
    "AiFactoryResource",
    "PasskeyV2Resource",
    "EmailMfaV2Resource",
    "VNeIdeKycResource",
    "WillExpiredResource",
    "UrlShortenerResource",
    "ProxmoxBackupResource",
    "CephS3Resource",
    "PmgResource",
    "ProxmoxResource",
    "IpamResource",
    "PartnerResource",
]
