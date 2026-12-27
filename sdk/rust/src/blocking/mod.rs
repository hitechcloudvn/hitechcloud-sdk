//! Blocking client (feature `blocking`).
//!
//! It wraps the async client and runs it on its own single-threaded Tokio runtime, so it must
//! not be used from inside an async runtime.
//!
//! ```no_run
//! # fn run() -> hitechcloud_sdk::Result<()> {
//! let client = hitechcloud_sdk::blocking::HiTechCloud::new()?;
//! let balance = client.billing.get_balance()?;
//! for ticket in client.paginate("/tickets", "tickets").per_page(50).collect_all()? {
//!     println!("{}", ticket["subject"]);
//! }
//! # Ok(()) }
//! ```

mod resources;

use std::sync::Arc;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;
use tokio::runtime::Runtime;

pub use self::resources::*;
use crate::config::ClientBuilder;
use crate::error::{Error, Result};

/// Blocking: account authentication (`client.auth`).
#[derive(Clone)]
pub struct AuthResource {
    pub(crate) rt: Arc<Runtime>,
    pub(crate) inner: crate::resources::AuthResource,
}

impl AuthResource {
    /// `POST /login`; stores the token pair.
    pub fn login(&self, username: &str, password: &str) -> Result<Value> {
        self.rt.block_on(self.inner.login(username, password))
    }

    /// `POST /logout`; clears the stored tokens.
    pub fn logout(&self) -> Result<Value> {
        self.rt.block_on(self.inner.logout())
    }

    /// `POST /token` with the stored refresh token.
    pub fn refresh_token(&self) -> Result<Value> {
        self.rt.block_on(self.inner.refresh_token())
    }

    /// `POST /revoke`.
    pub fn revoke_token(&self) -> Result<Value> {
        self.rt.block_on(self.inner.revoke_token())
    }

    /// `POST /passwordreset`.
    pub fn password_reset(&self, email: &str) -> Result<Value> {
        self.rt.block_on(self.inner.password_reset(email))
    }

    /// `POST /signup`.
    pub fn signup(
        &self,
        email: &str,
        password: &str,
        first_name: &str,
        last_name: &str,
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.signup(email, password, first_name, last_name))
    }
}

/// Blocking client for the HiTechCloud User API; same settings and behaviour as
/// [`crate::HiTechCloud`].
#[derive(Clone)]
pub struct HiTechCloud {
    rt: Arc<Runtime>,
    inner: crate::HiTechCloud,
    /// Account authentication.
    pub auth: AuthResource,
    /// Affiliate: affiliate program management.
    pub affiliate: AffiliateResource,
    /// AffiliatesAdvanced: advanced affiliate management with client_id.
    pub affiliates_advanced: AffiliatesAdvancedResource,
    /// HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters.
    pub ai_factory: AiFactoryResource,
    /// Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power.
    pub bare_metal: BareMetalResource,
    /// Billing & Contracts: balance, invoices, payment methods.
    pub billing: BillingResource,
    /// Cart: shopping cart management.
    pub cart: CartResource,
    /// Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation.
    pub ceph_s3: CephS3Resource,
    /// Cloud GPU: GPU instance management.
    pub cloud_gpu: CloudGpuResource,
    /// Cloud Instance: full VM lifecycle management.
    pub cloud_instance: CloudInstanceResource,
    /// Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces.
    pub cloud_service: CloudServiceResource,
    /// Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE.
    pub cloud_vm: CloudVmResource,
    /// Collocation Services: PDU port management.
    pub collocation: CollocationResource,
    /// Contacts: manage account contacts.
    pub contacts: ContactsResource,
    /// DNS: zones and records management for services.
    pub dns: DnsResource,
    /// DNS Manage: domain DNS records, DNSSEC, nameserver registration.
    pub dns_manage: DnsManageResource,
    /// Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding.
    pub domains: DomainsResource,
    /// EmailMfaV2: email-based MFA management.
    pub email_mfa_v2: EmailMfaV2Resource,
    /// Hosting Services: reinstall, status, bandwidth, reset.
    pub hosting: HostingResource,
    /// HiTechCloudIPAM: IP addresses, subnets, reverse DNS.
    pub ipam: IpamResource,
    /// LocationV2: countries, states, cities lookup.
    pub location_v2: LocationV2Resource,
    /// Network Services: IP addresses and reverse DNS for services.
    pub network_services: NetworkServicesResource,
    /// Notifications: manage notification preferences.
    pub notifications: NotificationsResource,
    /// Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates.
    pub partner: PartnerResource,
    /// PasskeyV2: passkey-based MFA management.
    pub passkey_v2: PasskeyV2Resource,
    /// HiTechCloudPMG: mail filtering configuration and management.
    pub pmg: PmgResource,
    /// HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth.
    pub proxmox: ProxmoxResource,
    /// Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token.
    pub proxmox_backup: ProxmoxBackupResource,
    /// Service Status: list and manage service statuses.
    pub service_status: ServiceStatusResource,
    /// Services: list, details, cancel, renew, billing cycle.
    pub services: ServicesResource,
    /// SSL Certificates: list, order, download certificates.
    pub ssl: SslResource,
    /// Support: tickets, departments, news, knowledgebase.
    pub support: SupportResource,
    /// URL Shortener: shorten URLs, manage links, stats.
    pub url_shortener: UrlShortenerResource,
    /// User Profile: view/update account details, logs.
    pub users: UsersResource,
    /// vCloudStack Public Cloud: rescue, unrescue, console, usage.
    pub vcloudstack: VCloudStackResource,
    /// VNeIDEKYC: eKYC identity verification and organization verification.
    pub vneidekyc: VNeIdeKycResource,
    /// Virtualizor: VPS management via Virtualizor panel.
    pub virtualizor: VirtualizorResource,
    /// WillExpired: expiring services and domains management.
    pub will_expired: WillExpiredResource,
}

impl std::fmt::Debug for HiTechCloud {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HiTechCloud")
            .field("base_url", &self.inner.base_url())
            .finish_non_exhaustive()
    }
}

impl HiTechCloud {
    /// Client configured from the environment (see [`ClientBuilder`]).
    pub fn new() -> Result<Self> {
        ClientBuilder::default().build_blocking()
    }

    /// Builder; finish with [`ClientBuilder::build_blocking`].
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    pub(crate) fn from_async(inner: crate::HiTechCloud) -> Result<Self> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| Error::Config(format!("cannot start the Tokio runtime: {e}")))?;
        let rt = Arc::new(rt);
        Ok(Self {
            auth: AuthResource {
                rt: rt.clone(),
                inner: inner.auth.clone(),
            },
            affiliate: AffiliateResource {
                rt: rt.clone(),
                inner: inner.affiliate.clone(),
            },
            affiliates_advanced: AffiliatesAdvancedResource {
                rt: rt.clone(),
                inner: inner.affiliates_advanced.clone(),
            },
            ai_factory: AiFactoryResource {
                rt: rt.clone(),
                inner: inner.ai_factory.clone(),
            },
            bare_metal: BareMetalResource {
                rt: rt.clone(),
                inner: inner.bare_metal.clone(),
            },
            billing: BillingResource {
                rt: rt.clone(),
                inner: inner.billing.clone(),
            },
            cart: CartResource {
                rt: rt.clone(),
                inner: inner.cart.clone(),
            },
            ceph_s3: CephS3Resource {
                rt: rt.clone(),
                inner: inner.ceph_s3.clone(),
            },
            cloud_gpu: CloudGpuResource {
                rt: rt.clone(),
                inner: inner.cloud_gpu.clone(),
            },
            cloud_instance: CloudInstanceResource {
                rt: rt.clone(),
                inner: inner.cloud_instance.clone(),
            },
            cloud_service: CloudServiceResource {
                rt: rt.clone(),
                inner: inner.cloud_service.clone(),
            },
            cloud_vm: CloudVmResource {
                rt: rt.clone(),
                inner: inner.cloud_vm.clone(),
            },
            collocation: CollocationResource {
                rt: rt.clone(),
                inner: inner.collocation.clone(),
            },
            contacts: ContactsResource {
                rt: rt.clone(),
                inner: inner.contacts.clone(),
            },
            dns: DnsResource {
                rt: rt.clone(),
                inner: inner.dns.clone(),
            },
            dns_manage: DnsManageResource {
                rt: rt.clone(),
                inner: inner.dns_manage.clone(),
            },
            domains: DomainsResource {
                rt: rt.clone(),
                inner: inner.domains.clone(),
            },
            email_mfa_v2: EmailMfaV2Resource {
                rt: rt.clone(),
                inner: inner.email_mfa_v2.clone(),
            },
            hosting: HostingResource {
                rt: rt.clone(),
                inner: inner.hosting.clone(),
            },
            ipam: IpamResource {
                rt: rt.clone(),
                inner: inner.ipam.clone(),
            },
            location_v2: LocationV2Resource {
                rt: rt.clone(),
                inner: inner.location_v2.clone(),
            },
            network_services: NetworkServicesResource {
                rt: rt.clone(),
                inner: inner.network_services.clone(),
            },
            notifications: NotificationsResource {
                rt: rt.clone(),
                inner: inner.notifications.clone(),
            },
            partner: PartnerResource {
                rt: rt.clone(),
                inner: inner.partner.clone(),
            },
            passkey_v2: PasskeyV2Resource {
                rt: rt.clone(),
                inner: inner.passkey_v2.clone(),
            },
            pmg: PmgResource {
                rt: rt.clone(),
                inner: inner.pmg.clone(),
            },
            proxmox: ProxmoxResource {
                rt: rt.clone(),
                inner: inner.proxmox.clone(),
            },
            proxmox_backup: ProxmoxBackupResource {
                rt: rt.clone(),
                inner: inner.proxmox_backup.clone(),
            },
            service_status: ServiceStatusResource {
                rt: rt.clone(),
                inner: inner.service_status.clone(),
            },
            services: ServicesResource {
                rt: rt.clone(),
                inner: inner.services.clone(),
            },
            ssl: SslResource {
                rt: rt.clone(),
                inner: inner.ssl.clone(),
            },
            support: SupportResource {
                rt: rt.clone(),
                inner: inner.support.clone(),
            },
            url_shortener: UrlShortenerResource {
                rt: rt.clone(),
                inner: inner.url_shortener.clone(),
            },
            users: UsersResource {
                rt: rt.clone(),
                inner: inner.users.clone(),
            },
            vcloudstack: VCloudStackResource {
                rt: rt.clone(),
                inner: inner.vcloudstack.clone(),
            },
            vneidekyc: VNeIdeKycResource {
                rt: rt.clone(),
                inner: inner.vneidekyc.clone(),
            },
            virtualizor: VirtualizorResource {
                rt: rt.clone(),
                inner: inner.virtualizor.clone(),
            },
            will_expired: WillExpiredResource {
                rt: rt.clone(),
                inner: inner.will_expired.clone(),
            },
            rt,
            inner,
        })
    }

    /// The async client this one wraps.
    pub fn as_async(&self) -> &crate::HiTechCloud {
        &self.inner
    }

    /// Resolved base URL.
    pub fn base_url(&self) -> &str {
        self.inner.base_url()
    }

    /// Current bearer token (empty when none).
    pub fn token(&self) -> String {
        self.inner.token()
    }

    /// Current refresh token (empty when none).
    pub fn refresh_token(&self) -> String {
        self.inner.refresh_token()
    }

    /// Replaces the bearer token.
    pub fn set_token(&self, token: impl Into<String>) {
        self.inner.set_token(token);
    }

    /// Removes the bearer and refresh tokens.
    pub fn clear_tokens(&self) {
        self.inner.clear_tokens();
    }

    /// See [`crate::HiTechCloud::login`].
    pub fn login(&self, username: &str, password: &str) -> Result<Value> {
        self.rt.block_on(self.inner.login(username, password))
    }

    /// See [`crate::HiTechCloud::login_with_code`].
    pub fn login_with_code(&self, username: &str, password: &str, code: &str) -> Result<Value> {
        self.rt
            .block_on(self.inner.login_with_code(username, password, code))
    }

    /// See [`crate::HiTechCloud::refresh`].
    pub fn refresh(&self) -> Result<Value> {
        self.rt.block_on(self.inner.refresh())
    }

    /// See [`crate::HiTechCloud::logout`].
    pub fn logout(&self) -> Result<Value> {
        self.rt.block_on(self.inner.logout())
    }

    /// See [`crate::HiTechCloud::request`].
    pub fn request<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
        query: &[(&str, &str)],
    ) -> Result<Value> {
        self.rt
            .block_on(self.inner.request(method, path, body, query))
    }

    /// See [`crate::HiTechCloud::get`].
    pub fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Value> {
        self.rt.block_on(self.inner.get(path, query))
    }

    /// See [`crate::HiTechCloud::paginate`].
    pub fn paginate(&self, path: &str, items_key: &str) -> Paginator {
        Paginator {
            rt: self.rt.clone(),
            inner: self.inner.paginate(path, items_key),
        }
    }
}

/// Blocking [`crate::Paginator`].
#[must_use]
pub struct Paginator {
    rt: Arc<Runtime>,
    inner: crate::Paginator,
}

impl Paginator {
    /// Page size (`perpage`).
    pub fn per_page(self, size: u32) -> Self {
        Self {
            rt: self.rt,
            inner: self.inner.per_page(size),
        }
    }

    /// Extra query parameter sent with every page.
    pub fn param(self, key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            rt: self.rt,
            inner: self.inner.param(key, value),
        }
    }

    /// Fetches the next page; `Ok(None)` when the list is exhausted.
    pub fn next_page(&mut self) -> Result<Option<Vec<Value>>> {
        self.rt.block_on(self.inner.next_page())
    }

    /// Fetches every remaining page and returns all items.
    pub fn collect_all(self) -> Result<Vec<Value>> {
        self.rt.block_on(self.inner.collect_all())
    }
}
