# HiTechCloud Client
struct Client
    http::HttpClient
    affiliate::AffiliateResource
    affiliatesAdvanced::AffiliatesAdvancedResource
    aiFactory::AiFactoryResource
    auth::AuthResource
    bareMetal::BareMetalResource
    billing::BillingResource
    cart::CartResource
    cephS3::CephS3Resource
    cloudGpu::CloudGpuResource
    cloudInstance::CloudInstanceResource
    cloudService::CloudServiceResource
    cloudVm::CloudVmResource
    collocation::CollocationResource
    contacts::ContactsResource
    dns::DnsResource
    dnsManage::DnsManageResource
    domains::DomainsResource
    emailMfaV2::EmailMfaV2Resource
    hosting::HostingResource
    ipam::IpamResource
    locationV2::LocationV2Resource
    networkServices::NetworkServicesResource
    notifications::NotificationsResource
    partner::PartnerResource
    passkeyV2::PasskeyV2Resource
    pmg::PmgResource
    proxmox::ProxmoxResource
    proxmoxBackup::ProxmoxBackupResource
    serviceStatus::ServiceStatusResource
    services::ServicesResource
    ssl::SSLResource
    support::SupportResource
    urlShortener::UrlShortenerResource
    users::UsersResource
    vcloudstack::VCloudStackResource
    virtualizor::VirtualizorResource
    vneidekyc::VNeIdeKycResource
    willExpired::WillExpiredResource
end

function Client(;
    base_url::String = BASE_URL_PRODUCTION,
    token::Union{String,Nothing} = nothing,
    timeout::Int = 30,
    max_retries::Int = 3
)
    http = HttpClient(; base_url = base_url, token = token, timeout = timeout, max_retries = max_retries)
    Client(
        http,
        AffiliateResource(http),
        AffiliatesAdvancedResource(http),
        AiFactoryResource(http),
        AuthResource(http),
        BareMetalResource(http),
        BillingResource(http),
        CartResource(http),
        CephS3Resource(http),
        CloudGpuResource(http),
        CloudInstanceResource(http),
        CloudServiceResource(http),
        CloudVmResource(http),
        CollocationResource(http),
        ContactsResource(http),
        DnsResource(http),
        DnsManageResource(http),
        DomainsResource(http),
        EmailMfaV2Resource(http),
        HostingResource(http),
        IpamResource(http),
        LocationV2Resource(http),
        NetworkServicesResource(http),
        NotificationsResource(http),
        PartnerResource(http),
        PasskeyV2Resource(http),
        PmgResource(http),
        ProxmoxResource(http),
        ProxmoxBackupResource(http),
        ServiceStatusResource(http),
        ServicesResource(http),
        SSLResource(http),
        SupportResource(http),
        UrlShortenerResource(http),
        UsersResource(http),
        VCloudStackResource(http),
        VirtualizorResource(http),
        VNeIdeKycResource(http),
        WillExpiredResource(http),
    )
end
