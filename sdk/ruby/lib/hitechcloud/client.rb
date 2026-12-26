# frozen_string_literal: true

module HiTechCloud
  class Client
    attr_reader :auth, :users, :affiliate, :billing, :support, :contacts,
                :domains, :dns_manage, :ssl, :services, :cart, :dns,
                :notifications, :virtualizor, :cloud_gpu, :cloud_service,
                :network_services, :service_status, :bare_metal, :collocation,
                :vcloudstack, :hosting, :location_v2, :cloud_instance, :cloud_vm,
                :affiliates_advanced, :ai_factory, :passkey_v2, :email_mfa_v2,
                :vneidekyc, :will_expired, :url_shortener, :proxmox_backup,
                :ceph_s3, :pmg, :proxmox, :ipam, :partner

    # token: personal access token hbuat_... (recommended) or JWT; nil reads HITECHCLOUD_TOKEN.
    # base_url: preset (production, ote, legacy) or URL; nil reads HITECHCLOUD_API_URL, then production.
    # email/password: password login, done lazily on the first request (2FA via two_factor_code/two_factor_handler).
    def initialize(token: nil, email: nil, password: nil,
                   base_url: nil, sandbox: false,
                   timeout: 30, max_retries: 3, refresh_token: nil,
                   two_factor_code: nil, two_factor_handler: nil, max_retry_delay: 30)
      base_url = OTE_URL if sandbox

      @http = HTTPClient.new(HiTechCloud.resolve_base_url(base_url), timeout: timeout,
                                                                     max_retries: max_retries,
                                                                     max_retry_delay: max_retry_delay)
      token ||= HiTechCloud.env(ENV_TOKEN)
      @http.token = token
      @http.refresh_token = refresh_token || HiTechCloud.env(ENV_REFRESH_TOKEN)
      if token.nil? && email.nil?
        email = HiTechCloud.env(ENV_USERNAME)
        password = ENV.fetch(ENV_PASSWORD, nil)
      end
      @http.username = email
      @http.password = password
      handler = two_factor_handler
      handler ||= ->(_challenge) { two_factor_code } if two_factor_code
      @http.two_factor_handler = handler

      @auth = Resources::Auth.new(@http)
      @users = Resources::Users.new(@http)
      @affiliate = Resources::Affiliate.new(@http)
      @billing = Resources::Billing.new(@http)
      @support = Resources::Support.new(@http)
      @contacts = Resources::Contacts.new(@http)
      @domains = Resources::Domains.new(@http)
      @dns_manage = Resources::DnsManage.new(@http)
      @ssl = Resources::Ssl.new(@http)
      @services = Resources::Services.new(@http)
      @cart = Resources::Cart.new(@http)
      @dns = Resources::Dns.new(@http)
      @notifications = Resources::Notifications.new(@http)
      @virtualizor = Resources::Virtualizor.new(@http)
      @cloud_gpu = Resources::CloudGpu.new(@http)
      @cloud_service = Resources::CloudService.new(@http)
      @network_services = Resources::NetworkServices.new(@http)
      @service_status = Resources::ServiceStatus.new(@http)
      @bare_metal = Resources::BareMetal.new(@http)
      @collocation = Resources::Collocation.new(@http)
      @vcloudstack = Resources::Vcloudstack.new(@http)
      @hosting = Resources::Hosting.new(@http)
      @location_v2 = Resources::LocationV2.new(@http)
      @cloud_instance = Resources::CloudInstance.new(@http)
      @cloud_vm = Resources::CloudVm.new(@http)
      @affiliates_advanced = Resources::AffiliatesAdvanced.new(@http)
      @ai_factory = Resources::AiFactory.new(@http)
      @passkey_v2 = Resources::PasskeyV2.new(@http)
      @email_mfa_v2 = Resources::EmailMfaV2.new(@http)
      @vneidekyc = Resources::Vneidekyc.new(@http)
      @will_expired = Resources::WillExpired.new(@http)
      @url_shortener = Resources::UrlShortener.new(@http)
      @proxmox_backup = Resources::ProxmoxBackup.new(@http)
      @ceph_s3 = Resources::CephS3.new(@http)
      @pmg = Resources::Pmg.new(@http)
      @proxmox = Resources::Proxmox.new(@http)
      @ipam = Resources::Ipam.new(@http)
      @partner = Resources::Partner.new(@http)

    end

    def base_url
      @http.base_url
    end

    def token
      @http.token
    end

    def refresh_token
      @http.refresh_token
    end

    # POST /login and store the token pair.
    def login(email, password, code: nil)
      @http.login(email, password, code: code)
    end

    # POST /token now (done automatically on 401).
    def refresh
      @http.refresh
    end

    # POST /logout and clear stored tokens, even on error.
    def logout
      @http.post('/logout')
    ensure
      @http.token = nil
      @http.refresh_token = nil
      @http.username = nil
      @http.password = nil
    end

    # Call any endpoint; path has no /api prefix, e.g. request(:get, '/details').
    def request(method, path, body: nil, params: nil)
      @http.request(method, path, body: body, params: params)
    end
  end
end
