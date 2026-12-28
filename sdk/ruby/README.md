> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud Ruby SDK

Ruby SDK for HiTechCloud UserAPI - Manage hosting, domains, DNS, SSL, billing, and more.

## v2: base URL, authentication, retries

Presets: `production` (default, `https://api.hitechcloud.vn/api`), `ote` (`https://ote.hitechcloud.vn/api`), `legacy` (`https://api.hitechcloud.vn/api`). The `/api` prefix is part of the base URL; endpoint paths never repeat it. `https://my.hitechcloud.vn/api` is closed to external callers and redirects (308) to `https://api.hitechcloud.vn/api`; HTTP clients often drop `Authorization` on redirects, so use the presets above. Environment variables: `HITECHCLOUD_API_URL`, `HITECHCLOUD_TOKEN` (personal access token `hbuat_...`, recommended), `HITECHCLOUD_REFRESH_TOKEN`, `HITECHCLOUD_USERNAME`/`HITECHCLOUD_PASSWORD`.

```ruby
client = HiTechCloud::Client.new                                    # HITECHCLOUD_API_URL + HITECHCLOUD_TOKEN
legacy = HiTechCloud::Client.new(token: 'hbuat_...', base_url: 'legacy')
ote = HiTechCloud::Client.new(base_url: 'ote', email: 'demo@ote.hitechcloud.vn', password: 'ote-demo-2026',
                              two_factor_handler: ->(challenge) { gets.strip })
raw = client.request(:get, '/details')
```

JWTs are refreshed once on `401` (`POST /token`); a second factor is sent in `code`/`mfa` when the server asks for it. `429` is retried for every method, `502`/`503`/`504` only for GET, honouring `Retry-After`. User-Agent: `hitechcloud-sdk-ruby/2.3.0`. Docs: <https://developers.hitechcloud.vn/sdk>

## Installation

The gem is not on rubygems.org yet; install it from the git tag (or from GitHub Packages):

```ruby
# In your Gemfile
gem "hitechcloud", git: "https://github.com/hitechcloudvn/hitechcloud-sdk", glob: "sdk/ruby/*.gemspec", tag: "v2.3.0"
```

## Quick Start

```ruby
require 'hitechcloud'

# Login with email/password
client = HiTechCloud::Client.new(
  email: 'user@example.com',
  password: 'password'
)

# Or with API token
client = HiTechCloud::Client.new(token: 'your-api-token')

# List services
services = client.services.list

# Get domain details
domain = client.domains.get(123)

# Logout
client.logout
```

## Configuration

```ruby
client = HiTechCloud::Client.new(
  token: 'your-token',          # API token
  email: 'user@example.com',    # Email for auto-login
  password: 'password',         # Password for auto-login
  base_url: 'https://...',      # Custom base URL
  sandbox: true,                # Use sandbox environment
  timeout: 30,                  # Request timeout (seconds)
  max_retries: 3                # Max retry attempts
)
```

## Resources

### Auth
```ruby
client.auth.login(email, password)
client.auth.logout
client.auth.refresh_token
client.auth.revoke_token
client.auth.password_reset(email)
client.auth.signup(email:, password:, first_name:, last_name:)
```

### Users
```ruby
client.users.get_details
client.users.update_details(data)
client.users.get_logs
```

### Services
```ruby
client.services.list(params)
client.services.get(service_id)
client.services.list_methods
client.services.cancel(service_id, reason)
client.services.get_label(service_id)
client.services.set_label(service_id, label)
client.services.renew(service_id)
client.services.list_billing_cycles(service_id)
client.services.change_billing_cycle(service_id, billing_cycle)
```

### Domains
```ruby
client.domains.list(params)
client.domains.get(domain_id)
client.domains.get_by_name(name)
client.domains.whois(domain)
client.domains.check_availability(domain)
client.domains.get_nameservers(domain_id)
client.domains.update_nameservers(domain_id, ns)
client.domains.get_epp_code(domain_id)
client.domains.order(domain: 'example.com', years: 1)
client.domains.renew(domain_id, years)
```

### DNS Manage
```ruby
client.dns_manage.get_records(domain_id)
client.dns_manage.create_record(domain_id, data)
client.dns_manage.update_record(domain_id, record_id, data)
client.dns_manage.delete_record(domain_id, record_id)
client.dns_manage.get_record_types
client.dns_manage.get_dnssec_records(domain_id)
```

### DNS
```ruby
client.dns.list(params)
client.dns.list_for_service(service_id)
client.dns.add_zone(data)
client.dns.get_zone(zone_id)
client.dns.delete_zone(zone_id)
client.dns.add_record(zone_id, data)
client.dns.edit_record(zone_id, record_id, data)
client.dns.delete_record(zone_id, record_id)
```

### SSL
```ruby
client.ssl.list(params)
client.ssl.get(ssl_id)
client.ssl.download(ssl_id)
client.ssl.list_available(params)
client.ssl.order(data)
client.ssl.list_server_software
```

### Billing
```ruby
client.billing.get_balance
client.billing.list_invoices(params)
client.billing.get_invoice(invoice_id)
client.billing.apply_credit(amount)
client.billing.get_payment_methods
client.billing.get_payment_fees
```

### Support
```ruby
client.support.list_departments
client.support.list_tickets(params)
client.support.get_ticket(ticket_id)
client.support.create_ticket(data)
client.support.reply_ticket(ticket_id, message)
client.support.close_ticket(ticket_id)
client.support.list_news(params)
client.support.list_kb_categories
client.support.list_kb_articles(params)
client.support.search_kb(query)
client.support.list_announcements(params)
```

### Contacts
```ruby
client.contacts.list(params)
client.contacts.get(contact_id)
client.contacts.create(data)
client.contacts.update(contact_id, data)
client.contacts.delete(contact_id)
```

### Cart
```ruby
client.cart.get
client.cart.add(data)
client.cart.remove(item_id)
client.cart.apply_promo(code)
client.cart.checkout(data)
client.cart.get_payment_methods
```

### Notifications
```ruby
client.notifications.list(params)
client.notifications.get_preferences
client.notifications.update_preferences(data)
```

### Affiliate
```ruby
client.affiliate.get_details
client.affiliate.get_balance
client.affiliate.get_payout
client.affiliate.update_payout(data)
client.affiliate.list_referrals(params)
client.affiliate.list_transactions(params)
```

### Cloud GPU
```ruby
client.cloud_gpu.list(params)
client.cloud_gpu.get(gpu_id)
client.cloud_gpu.start(gpu_id)
client.cloud_gpu.stop(gpu_id)
client.cloud_gpu.restart(gpu_id)
client.cloud_gpu.get_console(gpu_id)
```

### Virtualizor
```ruby
client.virtualizor.list(params)
client.virtualizor.get(vps_id)
client.virtualizor.start(vps_id)
client.virtualizor.stop(vps_id)
```

## Error Handling

```ruby
begin
  client.services.list
rescue HiTechCloud::AuthenticationError => e
  puts "Auth error: #{e.message}"
rescue HiTechCloud::NotFoundError => e
  puts "Not found: #{e.message}"
rescue HiTechCloud::RateLimitError => e
  puts "Rate limited, retry after: #{e.retry_after}s"
rescue HiTechCloud::ValidationError => e
  puts "Validation error: #{e.message}"
rescue HiTechCloud::EndpointNotAvailableError => e
  puts "Not in the User API: #{e.message}"
rescue HiTechCloud::ServerError => e
  puts "Server error: #{e.message}"
end
```

Since 2.3.0 the methods whose endpoint is not in the User API (`proxmox_backup`, `passkey_v2`, `email_mfa_v2`, `vneidekyc`, and `cloud_instance` storage/images/rDNS/VM IP add-remove/`rebuild_network`, `cloud_service.set_hostname`) are deprecated and raise `HiTechCloud::EndpointNotAvailableError` (a `HiTechCloud::Error`) without sending a request.

## License

MIT
