import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { EndpointNotAvailableError, HiTechCloud, HiTechCloudError, ValidationError } from "../src";
import { mockFetch } from "./helpers";

const BASE = "https://api.hitechcloud.vn/api";

function client(fetch: import("../src/http").FetchLike): HiTechCloud {
  return new HiTechCloud({ baseUrl: "production", token: "t", fetch });
}

describe("requests aligned with the User API spec (2.3.0)", () => {
  const cases: [string, string, (c: HiTechCloud) => Promise<unknown>, unknown][] = [
    ["POST", "/domain/7/sync", (c) => c.domains.sync(7), undefined],
    ["GET", "/domain/7/emforwarding", (c) => c.domains.getEmailForwarding(7), undefined],
    ["PUT", "/domain/7/emforwarding", (c) => c.domains.setEmailForwarding(7, { from: "a" }), { from: "a" }],
    ["POST", "/domain/lookup", (c) => c.domains.checkAvailability("example.vn"), { name: "example.vn" }],
    ["PUT", "/domain/7/dnssec", (c) => c.dnsManage.createDnssec(7, { flags: 257 }), { flags: 257 }],
    ["DELETE", "/domain/7/dnssec/k1", (c) => c.dnsManage.deleteDnssec(7, { key: "k1" }), undefined],
    ["POST", "/service/5/ips/9", (c) => c.bareMetal.updateIp(5, "9", { domain: "d" }), { domain: "d" }],
    ["POST", "/service/5/poweroff", (c) => c.bareMetal.powerAction(5, "off"), undefined],
    ["POST", "/service/5/poweron", (c) => c.bareMetal.powerAction(5, "poweron"), undefined],
    ["POST", "/service/5/reboot", (c) => c.bareMetal.powerAction(5, "Restart"), undefined],
    ["GET", "/service/5/bandwidth", (c) => c.hosting.getBandwidthGraphs(5), undefined],
    ["GET", "/service/5/vms/3/ips?iface=1", (c) => c.cloudInstance.getInterfaceIps(5, 3, 1), undefined],
  ];
  for (const [method, path, call, body] of cases) {
    it(`${method} ${path}`, async () => {
      const { fetch, calls } = mockFetch([{ body: { success: true } }]);
      await call(client(fetch));
      assert.equal(calls.length, 1);
      assert.equal(calls[0].method, method);
      assert.equal(calls[0].url, BASE + path);
      if (body !== undefined) assert.deepEqual(calls[0].body, body);
    });
  }
});

describe("methods without a User API endpoint", () => {
  const calls: ((c: HiTechCloud) => Promise<unknown>)[] = [
    (c) => c.proxmoxBackup.getConnectionInfo(1),
    (c) => c.proxmoxBackup.revokeToken(1),
    (c) => c.cloudInstance.listStorage(1, 2),
    (c) => c.cloudInstance.getRdns(1, 2),
    (c) => c.cloudInstance.addIp(1, 2, {}),
    (c) => c.cloudService.setHostname(1, 2, {}),
    (c) => c.emailMfaV2.disableMfa(),
    (c) => c.passkeyV2.disableMfa("client", 1),
    (c) => c.vneidekyc.getClientStatus(1),
  ];
  it("reject with EndpointNotAvailableError and send nothing", async () => {
    const { fetch, calls: sent } = mockFetch([]);
    const c = client(fetch);
    for (const call of calls) {
      await assert.rejects(call(c), (e: unknown) => {
        assert.ok(e instanceof EndpointNotAvailableError);
        assert.ok(e instanceof HiTechCloudError);
        assert.match(e.message, /not available in the HiTechCloud User API/);
        return true;
      });
    }
    await assert.rejects(c.bareMetal.powerAction(1, "explode"), ValidationError);
    await assert.rejects(c.dnsManage.deleteDnssec(1, {}), ValidationError);
    assert.equal(sent.length, 0);
  });
});
