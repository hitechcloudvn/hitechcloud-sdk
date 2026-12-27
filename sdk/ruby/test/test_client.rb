# frozen_string_literal: true

require_relative 'test_helper'

class TestHiTechCloud < Minitest::Test
  LEGACY = 'https://api.hitechcloud.vn/api'

  def setup
    %w[HITECHCLOUD_API_URL HITECHCLOUD_TOKEN HITECHCLOUD_REFRESH_TOKEN HITECHCLOUD_USERNAME HITECHCLOUD_PASSWORD].each { |k| ENV.delete(k) }
    WebMock.reset!
  end

  def client(**opts)
    c = HiTechCloud::Client.new(base_url: 'legacy', **opts)
    c.instance_variable_get(:@http).sleeper = ->(_s) {}
    c
  end

  def test_resolve_base_url
    assert_equal HiTechCloud::PRODUCTION_URL, HiTechCloud.resolve_base_url
    assert_equal HiTechCloud::OTE_URL, HiTechCloud.resolve_base_url('ote')
    assert_equal LEGACY, HiTechCloud.resolve_base_url('legacy')
    assert_equal 'https://example.test/api', HiTechCloud.resolve_base_url('https://example.test/api/')
    assert_equal 'https://example.test/api', HiTechCloud.resolve_base_url("https://example.test/api#{'/' * 10_000}")
    assert_raises(ArgumentError) { HiTechCloud.resolve_base_url('nope') }
  end

  def test_paths_have_no_api_prefix_and_env_token
    ENV['HITECHCLOUD_TOKEN'] = 'hbuat_env'
    stub = stub_request(:get, "#{LEGACY}/details")
           .with(headers: { 'Authorization' => 'Bearer hbuat_env', 'User-Agent' => HiTechCloud::USER_AGENT })
           .to_return(status: 200, body: '{"client":{}}')
    assert_equal({ 'client' => {} }, client.users.details)
    assert_requested stub
  end

  def test_retry_get_on_503_but_not_post
    stub_request(:get, "#{LEGACY}/service")
      .to_return({ status: 503, body: '{"error":"busy"}', headers: { 'Retry-After' => '1' } }, { status: 200, body: '{"services":[]}' })
    stub_request(:post, "#{LEGACY}/tickets").to_return(status: 503, body: '{"error":"down"}')
    c = client(token: 'hbuat_x')
    assert_equal({ 'services' => [] }, c.request(:get, '/service'))
    assert_raises(HiTechCloud::ServerError) { c.request(:post, '/tickets', body: {}) }
    assert_requested :post, "#{LEGACY}/tickets", times: 1
  end

  def test_rate_limit_beyond_cap
    stub_request(:get, "#{LEGACY}/details")
      .to_return(status: 429, body: '{"error":["to_many_requests"]}', headers: { 'Retry-After' => '3600' })
    error = assert_raises(HiTechCloud::RateLimitError) { client(token: 'hbuat_x').users.details }
    assert_equal 3600, error.retry_after
    assert_equal 'to_many_requests', error.message
  end

  def test_lazy_login_and_refresh_once
    stub_request(:post, "#{LEGACY}/login").to_return(status: 200, body: '{"token":"jwt1","refresh":"r1"}')
    stub_request(:get, "#{LEGACY}/details").with(headers: { 'Authorization' => 'Bearer jwt1' })
                                           .to_return(status: 401, body: '{"error":["invalid_token"]}')
    stub_request(:post, "#{LEGACY}/token?refresh_token=r1").to_return(status: 200, body: '{"token":"jwt2","refresh":"r2"}')
    stub_request(:get, "#{LEGACY}/details").with(headers: { 'Authorization' => 'Bearer jwt2' })
                                           .to_return(status: 200, body: '{"client":{}}')
    c = client(email: 'u@example.com', password: 'p')
    assert_equal({ 'client' => {} }, c.users.details)
    assert_equal 'r2', c.refresh_token
  end

  def test_two_factor
    stub_request(:post, "#{LEGACY}/login").to_return(status: 401, body: '{"error":["2fa_required"]}')
    assert_raises(HiTechCloud::TwoFactorRequiredError) { client.login('u@example.com', 'p') }
    WebMock.reset!
    stub_request(:post, "#{LEGACY}/login").with(body: { username: 'u@example.com', password: 'p' })
                                          .to_return(status: 200, body: '{"mfa_required":true,"mfa_token":"abc"}')
    stub_request(:post, "#{LEGACY}/login")
      .with(body: { username: 'u@example.com', password: 'p', code: '123456', mfa: '123456', mfa_token: 'abc' })
      .to_return(status: 200, body: '{"token":"jwt","refresh":"r"}')
    c = client(two_factor_code: '123456')
    c.login('u@example.com', 'p')
    assert_equal 'jwt', c.token
  end

  def test_resource_positional_body
    stub_request(:post, "#{LEGACY}/contact").with(body: { name: 'x' }).to_return(status: 200, body: '{}')
    client(token: 'hbuat_x').contacts.create_contact({ name: 'x' })
  end

  def test_exception_classes
    assert HiTechCloud::Error < StandardError
    assert HiTechCloud::TwoFactorRequiredError < HiTechCloud::AuthenticationError
  end
end
