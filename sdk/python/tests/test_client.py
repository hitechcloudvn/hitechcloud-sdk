"""Unit tests for the HiTechCloud Python SDK (HTTP mocked with `responses`)."""

from __future__ import annotations

import json

import pytest
import responses
from responses import matchers

from hitechcloud import (
    AuthenticationError,
    HiTechCloud,
    NotFoundError,
    RateLimitError,
    ServerError,
    TwoFactorRequiredError,
    resolve_base_url,
)
from hitechcloud.http_client import HTTPClient, parse_retry_after

LEGACY = "https://api.hitechcloud.vn/api"


def make(**kwargs: object) -> HiTechCloud:
    kwargs.setdefault("base_url", "legacy")
    kwargs.setdefault("env", {})
    client = HiTechCloud(**kwargs)  # type: ignore[arg-type]
    client._http._sleep = lambda _s: None
    return client


def test_base_url_presets() -> None:
    assert resolve_base_url(None, {}) == "https://api.hitechcloud.vn/api"
    assert resolve_base_url("ote", {}) == "https://ote.hitechcloud.vn/api"
    assert resolve_base_url("legacy", {}) == LEGACY
    assert resolve_base_url("my", {}) == LEGACY
    assert resolve_base_url("https://example.test/api/", {}) == "https://example.test/api"
    assert resolve_base_url(None, {"HITECHCLOUD_API_URL": "ote"}) == "https://ote.hitechcloud.vn/api"
    assert resolve_base_url("https://example.test/api" + "/" * 10_000, {}) == "https://example.test/api"
    with pytest.raises(ValueError):
        resolve_base_url("nope", {})


@responses.activate
@pytest.mark.parametrize(
    ("preset", "url"),
    [
        ("production", "https://api.hitechcloud.vn/api/tickets/42"),
        ("ote", "https://ote.hitechcloud.vn/api/tickets/42"),
        ("legacy", "https://api.hitechcloud.vn/api/tickets/42"),
    ],
)
def test_paths_have_no_api_prefix(preset: str, url: str) -> None:
    responses.get(url, json={"ticket": {}})
    make(base_url=preset, token="t").support.get_ticket("42")
    assert responses.calls[0].request.url == url


@responses.activate
def test_env_token_and_user_agent() -> None:
    responses.get(f"{LEGACY}/details", json={"client": {"id": 1}})
    client = make(env={"HITECHCLOUD_TOKEN": "hbuat_env"})
    assert client.users.get_details() == {"client": {"id": 1}}
    req = responses.calls[0].request
    assert req.headers["Authorization"] == "Bearer hbuat_env"
    assert req.headers["User-Agent"].startswith("hitechcloud-sdk-python/")


@responses.activate
def test_retry_get_on_503_with_retry_after() -> None:
    sleeps: list[float] = []
    responses.get(f"{LEGACY}/service", status=503, headers={"Retry-After": "2"}, json={"error": "busy"})
    responses.get(f"{LEGACY}/service", status=502, json={})
    responses.get(f"{LEGACY}/service", json={"services": []})
    client = make(token="t")
    client._http._sleep = sleeps.append
    client._http._rand = lambda: 0.5
    assert client.services.list() == {"services": []}
    assert len(responses.calls) == 3
    assert sleeps == [2.0, 0.75]


@responses.activate
def test_no_retry_for_post_on_503() -> None:
    responses.post(f"{LEGACY}/tickets", status=503, json={"error": "down"})
    with pytest.raises(ServerError):
        make(token="t").request("POST", "/tickets", json={})
    assert len(responses.calls) == 1


@responses.activate
def test_rate_limit_beyond_cap_raises() -> None:
    responses.get(f"{LEGACY}/details", status=429, headers={"Retry-After": "3600"}, json={"error": ["to_many_requests"]})
    with pytest.raises(RateLimitError) as info:
        make(token="t").users.get_details()
    assert info.value.retry_after == 3600
    assert info.value.status == 429
    assert info.value.message == "to_many_requests"
    assert len(responses.calls) == 1


@responses.activate
def test_retry_stops_after_max_retries() -> None:
    for _ in range(3):
        responses.get("https://x.test/x", status=504)
    http = HTTPClient("https://x.test", max_retries=2, sleep=lambda _s: None)
    with pytest.raises(ServerError):
        http.request("GET", "/x")
    assert len(responses.calls) == 3


def test_parse_retry_after() -> None:
    assert parse_retry_after("5") == 5
    assert parse_retry_after("Thu, 01 Jan 2026 00:00:10 GMT", now=1767225600) == 10
    assert parse_retry_after("soon") is None


@responses.activate
def test_lazy_login_and_refresh_once_on_401() -> None:
    responses.post(f"{LEGACY}/login", json={"token": "jwt1", "refresh": "r1"},
                   match=[matchers.json_params_matcher({"username": "u@example.com", "password": "p"})])
    responses.get(f"{LEGACY}/details", status=401, json={"error": ["invalid_token"]})
    responses.post(f"{LEGACY}/token", json={"token": "jwt2", "refresh": "r2"},
                   match=[matchers.query_param_matcher({"refresh_token": "r1"})])
    responses.get(f"{LEGACY}/details", json={"client": {"id": 1}})
    client = make(username="u@example.com", password="p")
    assert client.users.get_details() == {"client": {"id": 1}}
    assert "Authorization" not in responses.calls[0].request.headers
    assert responses.calls[1].request.headers["Authorization"] == "Bearer jwt1"
    assert "Authorization" not in responses.calls[2].request.headers
    assert responses.calls[3].request.headers["Authorization"] == "Bearer jwt2"
    assert client.refresh_token == "r2"


@responses.activate
def test_refresh_does_not_loop() -> None:
    responses.get(f"{LEGACY}/details", status=401, json={"error": "unauthorized"})
    responses.post(f"{LEGACY}/token", json={"token": "jwt2", "refresh": "r2"})
    responses.get(f"{LEGACY}/details", status=401, json={"error": "unauthorized"})
    with pytest.raises(AuthenticationError):
        make(token="jwt1", refresh_token="r1").users.get_details()
    assert len(responses.calls) == 3


@responses.activate
def test_personal_token_is_not_refreshed() -> None:
    responses.get(f"{LEGACY}/details", status=401, json={"error": "invalid_token"})
    with pytest.raises(AuthenticationError):
        make(token="hbuat_x").users.get_details()
    assert len(responses.calls) == 1


@responses.activate
def test_two_factor_required_without_code() -> None:
    responses.post(f"{LEGACY}/login", status=401, json={"error": ["2fa_required"]})
    with pytest.raises(TwoFactorRequiredError):
        make().login("u@example.com", "p")


@responses.activate
def test_two_factor_with_callback() -> None:
    responses.post(f"{LEGACY}/login", json={"mfa_required": True, "mfa_token": "abc"})
    responses.post(f"{LEGACY}/login", json={"token": "jwt", "refresh": "r"})
    client = make()
    result = client.login("u@example.com", "p", on_two_factor=lambda _challenge: "123456")
    assert result["token"] == "jwt"
    assert json.loads(responses.calls[1].request.body) == {
        "username": "u@example.com", "password": "p", "code": "123456", "mfa": "123456", "mfa_token": "abc",
    }
    assert client.token == "jwt"


@responses.activate
def test_logout_clears_tokens() -> None:
    responses.post(f"{LEGACY}/logout", json={"status": True})
    client = make(token="jwt", refresh_token="r")
    client.logout()
    assert client.token is None and client.refresh_token is None


@responses.activate
def test_not_found_error() -> None:
    responses.get(f"{LEGACY}/service/1", status=404, json={"error": ["not_found"]})
    with pytest.raises(NotFoundError) as info:
        make(token="t").services.get(1)
    assert info.value.status == 404
    assert info.value.body == {"error": ["not_found"]}


@responses.activate
def test_paginate() -> None:
    responses.get(f"{LEGACY}/tickets", json={"tickets": [{"id": 1}, {"id": 2}], "page": {"current": 0, "total": 2}},
                  match=[matchers.query_param_matcher({"page": "0", "perpage": "2"})])
    responses.get(f"{LEGACY}/tickets", json={"tickets": [{"id": 3}, {"id": 4}], "page": {"current": 1, "total": 2}},
                  match=[matchers.query_param_matcher({"page": "1", "perpage": "2"})])
    items = list(make(token="t").paginate("/tickets", "tickets", per_page=2))
    assert items == [{"id": 1}, {"id": 2}, {"id": 3}, {"id": 4}]
    assert len(responses.calls) == 2


def test_resource_groups_kept() -> None:
    client = make(token="t")
    for name in ("auth", "users", "services", "domains", "dns_manage", "dns", "ssl", "billing", "support", "partner"):
        assert hasattr(client, name)
