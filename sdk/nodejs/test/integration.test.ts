import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { HiTechCloud } from "../src";

// Optional live smoke test (read-only). Skipped unless HITECHCLOUD_TOKEN or
// HITECHCLOUD_USERNAME/HITECHCLOUD_PASSWORD are set. Set HITECHCLOUD_API_URL to choose the environment.
const enabled =
  Boolean(process.env.HITECHCLOUD_TOKEN) ||
  (Boolean(process.env.HITECHCLOUD_USERNAME) && Boolean(process.env.HITECHCLOUD_PASSWORD));

describe("integration (read-only)", { skip: !enabled }, () => {
  it("reads account endpoints", async () => {
    const c = new HiTechCloud();
    const details = await c.users.getDetails();
    assert.ok("client" in details);
    for (const [label, call] of [
      ["service", () => c.services.list()],
      ["domain", () => c.domains.list()],
      ["invoice", () => c.billing.listInvoices()],
      ["tickets", () => c.support.listTickets()],
      ["balance", () => c.billing.getBalance()],
    ] as const) {
      const result = await call();
      assert.equal(typeof result, "object", label);
    }
  });
});
