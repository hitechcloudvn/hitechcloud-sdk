"""Optional read-only live test. Runs only when HITECHCLOUD_TOKEN or
HITECHCLOUD_USERNAME/HITECHCLOUD_PASSWORD are set (HITECHCLOUD_API_URL selects the environment)."""

from __future__ import annotations

import os

import pytest

from hitechcloud import HiTechCloud

pytestmark = pytest.mark.skipif(
    not (os.environ.get("HITECHCLOUD_TOKEN") or (os.environ.get("HITECHCLOUD_USERNAME") and os.environ.get("HITECHCLOUD_PASSWORD"))),
    reason="set HITECHCLOUD_TOKEN or HITECHCLOUD_USERNAME/HITECHCLOUD_PASSWORD to run",
)


def test_read_endpoints() -> None:
    with HiTechCloud() as client:
        assert "client" in client.users.get_details()
        for call in (client.services.list, client.domains.list, client.billing.list_invoices,
                     client.support.list_tickets, client.billing.get_balance):
            assert isinstance(call(), dict)
