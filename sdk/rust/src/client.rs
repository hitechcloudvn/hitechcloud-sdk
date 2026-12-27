//! The async client.

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::config::{ClientBuilder, Settings};
use crate::error::Result;
use crate::pagination::Paginator;
use crate::resources::*;
use crate::transport::Transport;

/// Async client for the HiTechCloud User API. Cheap to clone (shared state).
///
/// ```no_run
/// # async fn run() -> hitechcloud_sdk::Result<()> {
/// use hitechcloud_sdk::HiTechCloud;
///
/// // Reads HITECHCLOUD_API_URL and HITECHCLOUD_TOKEN (or HITECHCLOUD_USERNAME / HITECHCLOUD_PASSWORD).
/// let client = HiTechCloud::new()?;
/// let details = client.users.get_details().await?;
/// println!("{}", details["client"]["email"]);
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct HiTechCloud {
    t: Arc<Transport>,
    /// Account authentication.
    pub auth: crate::resources::AuthResource,
    /// Affiliate: affiliate program management.
    pub affiliate: crate::resources::AffiliateResource,
    /// AffiliatesAdvanced: advanced affiliate management with client_id.
    pub affiliates_advanced: crate::resources::AffiliatesAdvancedResource,
    /// HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters.
    pub ai_factory: crate::resources::AiFactoryResource,
    /// Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power.
    pub bare_metal: crate::resources::BareMetalResource,
    /// Billing & Contracts: balance, invoices, payment methods.
    pub billing: crate::resources::BillingResource,
    /// Cart: shopping cart management.
    pub cart: crate::resources::CartResource,
    /// Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation.
    pub ceph_s3: crate::resources::CephS3Resource,
    /// Cloud GPU: GPU instance management.
    pub cloud_gpu: crate::resources::CloudGpuResource,
    /// Cloud Instance: full VM lifecycle management.
    pub cloud_instance: crate::resources::CloudInstanceResource,
    /// Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces.
    pub cloud_service: crate::resources::CloudServiceResource,
    /// Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE.
    pub cloud_vm: crate::resources::CloudVmResource,
    /// Collocation Services: PDU port management.
    pub collocation: crate::resources::CollocationResource,
    /// Contacts: manage account contacts.
    pub contacts: crate::resources::ContactsResource,
    /// DNS: zones and records management for services.
    pub dns: crate::resources::DnsResource,
    /// DNS Manage: domain DNS records, DNSSEC, nameserver registration.
    pub dns_manage: crate::resources::DnsManageResource,
    /// Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding.
    pub domains: crate::resources::DomainsResource,
    /// EmailMfaV2: email-based MFA management.
    pub email_mfa_v2: crate::resources::EmailMfaV2Resource,
    /// Hosting Services: reinstall, status, bandwidth, reset.
    pub hosting: crate::resources::HostingResource,
    /// HiTechCloudIPAM: IP addresses, subnets, reverse DNS.
    pub ipam: crate::resources::IpamResource,
    /// LocationV2: countries, states, cities lookup.
    pub location_v2: crate::resources::LocationV2Resource,
    /// Network Services: IP addresses and reverse DNS for services.
    pub network_services: crate::resources::NetworkServicesResource,
    /// Notifications: manage notification preferences.
    pub notifications: crate::resources::NotificationsResource,
    /// Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates.
    pub partner: crate::resources::PartnerResource,
    /// PasskeyV2: passkey-based MFA management.
    pub passkey_v2: crate::resources::PasskeyV2Resource,
    /// HiTechCloudPMG: mail filtering configuration and management.
    pub pmg: crate::resources::PmgResource,
    /// HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth.
    pub proxmox: crate::resources::ProxmoxResource,
    /// Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token.
    pub proxmox_backup: crate::resources::ProxmoxBackupResource,
    /// Service Status: list and manage service statuses.
    pub service_status: crate::resources::ServiceStatusResource,
    /// Services: list, details, cancel, renew, billing cycle.
    pub services: crate::resources::ServicesResource,
    /// SSL Certificates: list, order, download certificates.
    pub ssl: crate::resources::SslResource,
    /// Support: tickets, departments, news, knowledgebase.
    pub support: crate::resources::SupportResource,
    /// URL Shortener: shorten URLs, manage links, stats.
    pub url_shortener: crate::resources::UrlShortenerResource,
    /// User Profile: view/update account details, logs.
    pub users: crate::resources::UsersResource,
    /// vCloudStack Public Cloud: rescue, unrescue, console, usage.
    pub vcloudstack: crate::resources::VCloudStackResource,
    /// VNeIDEKYC: eKYC identity verification and organization verification.
    pub vneidekyc: crate::resources::VNeIdeKycResource,
    /// Virtualizor: VPS management via Virtualizor panel.
    pub virtualizor: crate::resources::VirtualizorResource,
    /// WillExpired: expiring services and domains management.
    pub will_expired: crate::resources::WillExpiredResource,
}

impl std::fmt::Debug for HiTechCloud {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HiTechCloud")
            .field("base_url", &self.t.base_url)
            .finish_non_exhaustive()
    }
}

impl HiTechCloud {
    /// Client configured from the environment (see [`ClientBuilder`]).
    pub fn new() -> Result<Self> {
        Self::builder().build()
    }

    /// Builder for custom settings.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    pub(crate) fn from_settings(settings: Settings) -> Self {
        let t = Arc::new(Transport::new(settings));
        Self {
            auth: AuthResource::new(t.clone()),
            affiliate: AffiliateResource::new(t.clone()),
            affiliates_advanced: AffiliatesAdvancedResource::new(t.clone()),
            ai_factory: AiFactoryResource::new(t.clone()),
            bare_metal: BareMetalResource::new(t.clone()),
            billing: BillingResource::new(t.clone()),
            cart: CartResource::new(t.clone()),
            ceph_s3: CephS3Resource::new(t.clone()),
            cloud_gpu: CloudGpuResource::new(t.clone()),
            cloud_instance: CloudInstanceResource::new(t.clone()),
            cloud_service: CloudServiceResource::new(t.clone()),
            cloud_vm: CloudVmResource::new(t.clone()),
            collocation: CollocationResource::new(t.clone()),
            contacts: ContactsResource::new(t.clone()),
            dns: DnsResource::new(t.clone()),
            dns_manage: DnsManageResource::new(t.clone()),
            domains: DomainsResource::new(t.clone()),
            email_mfa_v2: EmailMfaV2Resource::new(t.clone()),
            hosting: HostingResource::new(t.clone()),
            ipam: IpamResource::new(t.clone()),
            location_v2: LocationV2Resource::new(t.clone()),
            network_services: NetworkServicesResource::new(t.clone()),
            notifications: NotificationsResource::new(t.clone()),
            partner: PartnerResource::new(t.clone()),
            passkey_v2: PasskeyV2Resource::new(t.clone()),
            pmg: PmgResource::new(t.clone()),
            proxmox: ProxmoxResource::new(t.clone()),
            proxmox_backup: ProxmoxBackupResource::new(t.clone()),
            service_status: ServiceStatusResource::new(t.clone()),
            services: ServicesResource::new(t.clone()),
            ssl: SslResource::new(t.clone()),
            support: SupportResource::new(t.clone()),
            url_shortener: UrlShortenerResource::new(t.clone()),
            users: UsersResource::new(t.clone()),
            vcloudstack: VCloudStackResource::new(t.clone()),
            vneidekyc: VNeIdeKycResource::new(t.clone()),
            virtualizor: VirtualizorResource::new(t.clone()),
            will_expired: WillExpiredResource::new(t.clone()),
            t,
        }
    }

    /// Resolved base URL, e.g. `https://api.hitechcloud.vn/api`.
    pub fn base_url(&self) -> &str {
        &self.t.base_url
    }

    /// Current bearer token (empty when none).
    pub fn token(&self) -> String {
        self.t.token()
    }

    /// Current refresh token (empty when none).
    pub fn refresh_token(&self) -> String {
        self.t.refresh_token()
    }

    /// Replaces the bearer token.
    pub fn set_token(&self, token: impl Into<String>) {
        self.t.set_token(token.into());
    }

    /// Removes the bearer and refresh tokens.
    pub fn clear_tokens(&self) {
        self.t.clear_tokens();
    }

    /// Logs in with email and password (`POST /login`) and stores the token pair. When the
    /// server asks for a second factor, the handler set with
    /// [`ClientBuilder::two_factor`] is called; without one the call fails with
    /// [`Error::TwoFactorRequired`](crate::Error::TwoFactorRequired).
    pub async fn login(&self, username: &str, password: &str) -> Result<Value> {
        self.t.login(username, password, None).await
    }

    /// [`HiTechCloud::login`] with a second-factor code supplied up front.
    pub async fn login_with_code(
        &self,
        username: &str,
        password: &str,
        code: &str,
    ) -> Result<Value> {
        self.t.login(username, password, Some(code)).await
    }

    /// Exchanges the refresh token for a new pair (`POST /token`). Done automatically on `401`.
    pub async fn refresh(&self) -> Result<Value> {
        self.t.refresh().await
    }

    /// Calls `POST /logout` and clears the stored tokens (even when the call fails).
    pub async fn logout(&self) -> Result<Value> {
        self.auth.logout().await
    }

    /// Calls any endpoint. `path` has no `/api` prefix, e.g. `request(Method::GET, "/details", None::<&()>, &[])`.
    pub async fn request<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
        query: &[(&str, &str)],
    ) -> Result<Value> {
        let body = body.map(serde_json::to_value).transpose()?;
        self.t.call(method, path, body, query).await
    }

    /// `GET` shortcut of [`HiTechCloud::request`].
    pub async fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Value> {
        self.t.call(Method::GET, path, None, query).await
    }

    /// Paginator over a `?page=N&perpage=M` list, e.g. `paginate("/tickets", "tickets")`.
    pub fn paginate(&self, path: &str, items_key: &str) -> Paginator {
        Paginator::new(self.t.clone(), path, items_key)
    }
}
