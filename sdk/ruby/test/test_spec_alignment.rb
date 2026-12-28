# frozen_string_literal: true

require_relative 'test_helper'

# Methods aligned with openapi.json in 2.3.0, and methods whose endpoint is not in the User API.
class TestSpecAlignment < Minitest::Test
  BASE = 'https://api.hitechcloud.vn/api'

  def setup
    %w[HITECHCLOUD_API_URL HITECHCLOUD_TOKEN HITECHCLOUD_REFRESH_TOKEN HITECHCLOUD_USERNAME HITECHCLOUD_PASSWORD].each { |k| ENV.delete(k) }
    WebMock.reset!
    @c = HiTechCloud::Client.new(base_url: 'legacy', token: 'hbuat_x')
    @c.instance_variable_get(:@http).sleeper = ->(_s) {}
  end

  def expect_call(method, path, **with)
    stub = stub_request(method, "#{BASE}#{path}")
    stub = stub.with(**with) unless with.empty?
    stub.to_return(status: 200, body: '{}')
    yield
    assert_requested stub
  end

  def test_remapped_methods
    expect_call(:post, '/domain/7/sync') { @c.domains.sync_domain(7) }
    expect_call(:get, '/domain/7/emforwarding') { @c.domains.email_forwarding(7) }
    expect_call(:put, '/domain/7/emforwarding', body: { from: 'a@x.vn', to: 'b@y.vn' }) do
      @c.domains.update_email_forwarding(7, { from: 'a@x.vn', to: 'b@y.vn' })
    end
    expect_call(:post, '/domain/lookup', body: { name: 'example.vn' }) { @c.domains.availability('example.vn') }
    expect_call(:put, '/domain/7/dnssec') { @c.dns_manage.create_dnssec(7, { flags: 257 }) }
    expect_call(:delete, '/domain/7/dnssec/k1') { @c.dns_manage.delete_dnssec(7, 'k1') }
    expect_call(:post, '/service/3/ips/10.0.0.1') { @c.bare_metal.update_ip(3, '10.0.0.1', { domain: 'h.vn' }) }
    expect_call(:post, '/service/3/reboot') { @c.bare_metal.power(3, 'restart') }
    expect_call(:post, '/service/3/poweron') { @c.bare_metal.power(3, 'ON', nil) }
    expect_call(:post, '/service/3/poweroff') { @c.bare_metal.power(3, 'shutdown') }
    expect_call(:get, '/service/3/bandwidth') { @c.hosting.bandwidth_graphs(3) }
    expect_call(:get, '/service/3/vms/5/ips', query: { iface: '0' }) { @c.cloud_instance.interface_ips(3, 5, 0) }
    expect_call(:post, '/service/3/templates/9/update') { @c.ai_factory.update_template(3, 9, { name: 't' }) }
  end

  def test_argument_errors_send_nothing
    assert_raises(ArgumentError) { @c.bare_metal.power(3, 'dance') }
    assert_raises(ArgumentError) { @c.dns_manage.delete_dnssec(7) }
    assert_not_requested :any, /.*/
  end

  def test_endpoints_not_in_user_api
    error = assert_raises(HiTechCloud::EndpointNotAvailableError) { @c.proxmox_backup.credentials(1) }
    assert_kind_of HiTechCloud::Error, error
    assert_equal 'GET service/{id}/pbs/credentials', error.endpoint
    assert_includes error.message, 'not available in the HiTechCloud User API'
    [
      -> { @c.cloud_instance.vm_rdns(1, 2) },
      -> { @c.cloud_instance.set_vm_rdns(1, 2, {}) },
      -> { @c.cloud_instance.storage(1, 2) },
      -> { @c.cloud_instance.update_storage(1, 2, 3, {}) },
      -> { @c.cloud_instance.disk_usage(1, 2) },
      -> { @c.cloud_instance.images(1) },
      -> { @c.cloud_instance.create_image(1, {}) },
      -> { @c.cloud_instance.add_vm_ip(1, 2, {}) },
      -> { @c.cloud_instance.delete_vm_ip(1, 2, 3) },
      -> { @c.cloud_instance.rebuild_network(1, 2) },
      -> { @c.cloud_service.set_hostname(1, 2, {}) },
      -> { @c.passkey_v2.status('client', 1) },
      -> { @c.email_mfa_v2.status('client', 1) },
      -> { @c.vneidekyc.ekyc_session }
    ].each { |call| assert_raises(HiTechCloud::EndpointNotAvailableError) { call.call } }
    assert_not_requested :any, /.*/
  end
end
