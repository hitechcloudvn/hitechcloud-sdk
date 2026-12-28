"""Requests changed in 2.3.0 to match the User API spec, and methods without a spec endpoint."""

from __future__ import annotations

import json
from typing import Any, Callable

import pytest
import responses

from hitechcloud import EndpointNotAvailableError, HiTechCloud, HiTechCloudError, ValidationError

BASE = "https://api.hitechcloud.vn/api"


def make() -> HiTechCloud:
    client = HiTechCloud(base_url="production", token="t", env={})  # type: ignore[arg-type]
    client._http._sleep = lambda _s: None
    return client


CASES: list[tuple[str, str, Callable[[HiTechCloud], Any], Any]] = [
    ("POST", "/domain/7/sync", lambda c: c.domains.sync(7), None),
    ("GET", "/domain/7/emforwarding", lambda c: c.domains.get_email_forwarding(7), None),
    ("PUT", "/domain/7/emforwarding", lambda c: c.domains.update_email_forwarding(7, [{"from": "a"}]), {"entries": [{"from": "a"}]}),
    ("POST", "/domain/lookup", lambda c: c.domains.check_availability("example.vn"), {"name": "example.vn"}),
    ("PUT", "/domain/7/dnssec", lambda c: c.dns_manage.create_dnssec_record(7, flags=257), {"flags": 257}),
    ("DELETE", "/domain/7/dnssec/k1", lambda c: c.dns_manage.delete_dnssec_record(7, "k1"), None),
    ("POST", "/service/5/ips/9", lambda c: c.bare_metal.edit_ip(5, "9", domain="d"), {"domain": "d"}),
    ("POST", "/service/5/poweroff", lambda c: c.bare_metal.power_action(5, "off"), None),
    ("POST", "/service/5/poweron", lambda c: c.bare_metal.power_action(5, "poweron"), None),
    ("POST", "/service/5/reboot", lambda c: c.bare_metal.power_action(5, "Restart"), None),
    ("GET", "/service/5/bandwidth", lambda c: c.hosting.get_bandwidth_graphs(5), None),
    ("GET", "/service/5/vms/3/ips?iface=1", lambda c: c.cloud_instance.list_available_ips(5, 3, "1"), None),
]


@responses.activate
@pytest.mark.parametrize(("method", "path", "call", "body"), CASES)
def test_spec_aligned_request(method: str, path: str, call: Callable[[HiTechCloud], Any], body: Any) -> None:
    responses.add(method, BASE + path, json={"success": True})
    call(make())
    request = responses.calls[0].request
    assert request.method == method
    assert request.url == BASE + path
    if body is not None:
        assert json.loads(request.body or b"{}") == body


@responses.activate
@pytest.mark.parametrize(
    "call",
    [
        lambda c: c.proxmox_backup.get_connection_info(1),
        lambda c: c.proxmox_backup.revoke_token(1),
        lambda c: c.cloud_instance.list_disks(1, 2),
        lambda c: c.cloud_instance.get_rdns(1, 2),
        lambda c: c.cloud_instance.assign_ip(1, 2),
        lambda c: c.cloud_service.change_hostname(1, 2, "h"),
        lambda c: c.email_mfa_v2.disable_mfa(),
        lambda c: c.passkey_v2.disable_mfa("client", 1),
        lambda c: c.vneidekyc.get_client_status(1),
    ],
)
def test_endpoint_not_available_sends_nothing(call: Callable[[HiTechCloud], Any]) -> None:
    with pytest.raises(EndpointNotAvailableError) as info:
        call(make())
    assert isinstance(info.value, HiTechCloudError)
    assert "not available in the HiTechCloud User API" in str(info.value)
    assert len(responses.calls) == 0


@responses.activate
def test_invalid_arguments_send_nothing() -> None:
    with pytest.raises(ValidationError):
        make().bare_metal.power_action(1, "explode")
    with pytest.raises(ValidationError):
        make().dns_manage.delete_dnssec_record(1)
    assert len(responses.calls) == 0
