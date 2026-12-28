package hitechcloud

import (
	"errors"
	"testing"
)

// Requests changed in 2.3.0 to match the User API spec (openapi.json).
func TestSpecAlignedRequests(t *testing.T) {
	clearEnv(t)
	cases := []struct {
		name, method, path, query string
		body                      map[string]interface{}
		call                      func(c *HiTechCloud) error
	}{
		{"sync", "POST", "/api/domain/7/sync", "", nil, func(c *HiTechCloud) error { _, err := c.Domains.Sync(7); return err }},
		{"get forwarding", "GET", "/api/domain/7/emforwarding", "", nil, func(c *HiTechCloud) error { _, err := c.Domains.GetEmailForwarding(7); return err }},
		{"set forwarding", "PUT", "/api/domain/7/emforwarding", "", map[string]interface{}{"from": "a"}, func(c *HiTechCloud) error {
			_, err := c.Domains.SetEmailForwarding(7, map[string]interface{}{"from": "a"})
			return err
		}},
		{"lookup", "POST", "/api/domain/lookup", "", map[string]interface{}{"name": "example.vn"}, func(c *HiTechCloud) error {
			_, err := c.Domains.CheckAvailability("example.vn")
			return err
		}},
		{"dnssec add", "PUT", "/api/domain/7/dnssec", "", map[string]interface{}{"flags": "257"}, func(c *HiTechCloud) error {
			_, err := c.DnsManage.CreateDnssec(7, map[string]interface{}{"flags": "257"})
			return err
		}},
		{"dnssec delete", "DELETE", "/api/domain/7/dnssec/k1", "", nil, func(c *HiTechCloud) error {
			_, err := c.DnsManage.DeleteDnssec(7, map[string]interface{}{"key": "k1"})
			return err
		}},
		{"edit ip", "POST", "/api/service/5/ips/9", "", map[string]interface{}{"domain": "d"}, func(c *HiTechCloud) error {
			_, err := c.BareMetal.UpdateIp(5, "9", map[string]interface{}{"domain": "d"})
			return err
		}},
		{"power off", "POST", "/api/service/5/poweroff", "", nil, func(c *HiTechCloud) error { _, err := c.BareMetal.PowerAction(5, "off"); return err }},
		{"power on", "POST", "/api/service/5/poweron", "", nil, func(c *HiTechCloud) error { _, err := c.BareMetal.PowerAction(5, "poweron"); return err }},
		{"reboot", "POST", "/api/service/5/reboot", "", nil, func(c *HiTechCloud) error { _, err := c.BareMetal.PowerAction(5, "Restart"); return err }},
		{"bandwidth", "GET", "/api/service/5/bandwidth", "", nil, func(c *HiTechCloud) error { _, err := c.Hosting.GetBandwidthGraphs(5); return err }},
		{"iface ips", "GET", "/api/service/5/vms/3/ips", "iface=1", nil, func(c *HiTechCloud) error {
			_, err := c.CloudInstance.GetInterfaceIps(5, 3, "1")
			return err
		}},
	}
	for _, tc := range cases {
		srv, calls := fakeAPI(t, reply{body: `{}`})
		c := newTestClient(t, srv.URL, WithToken("t"))
		if err := tc.call(c); err != nil {
			t.Fatalf("%s: %v", tc.name, err)
		}
		got := (*calls)[0]
		if got.method != tc.method || got.path != tc.path || got.query != tc.query {
			t.Errorf("%s: got %s %s?%s, want %s %s?%s", tc.name, got.method, got.path, got.query, tc.method, tc.path, tc.query)
		}
		for k, v := range tc.body {
			if got.body[k] != v {
				t.Errorf("%s: body[%s] = %v, want %v", tc.name, k, got.body[k], v)
			}
		}
	}
}

func TestEndpointNotAvailableSendsNothing(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t)
	c := newTestClient(t, srv.URL, WithToken("t"))
	calls2 := []func() (map[string]interface{}, error){
		func() (map[string]interface{}, error) { return c.ProxmoxBackup.GetConnectionInfo(1) },
		func() (map[string]interface{}, error) { return c.ProxmoxBackup.RevokeToken(1) },
		func() (map[string]interface{}, error) { return c.CloudInstance.ListStorage(1, 2) },
		func() (map[string]interface{}, error) { return c.CloudInstance.GetRdns(1, 2) },
		func() (map[string]interface{}, error) { return c.CloudInstance.AddIp(1, 2, nil) },
		func() (map[string]interface{}, error) { return c.CloudService.SetHostname(1, 2, nil) },
		func() (map[string]interface{}, error) { return c.EmailMfaV2.SendCode(nil) },
		func() (map[string]interface{}, error) { return c.PasskeyV2.DisableMfa("client", 1) },
		func() (map[string]interface{}, error) { return c.VNeIdeKyc.GetClientStatus(1) },
	}
	for i, f := range calls2 {
		_, err := f()
		var nae *EndpointNotAvailableError
		if !errors.Is(err, ErrEndpointNotAvailable) || !errors.As(err, &nae) || nae.Operation == "" {
			t.Errorf("call %d: got %v, want EndpointNotAvailableError", i, err)
		}
	}
	if _, err := c.BareMetal.PowerAction(1, "explode"); err == nil {
		t.Error("invalid power action: expected error")
	}
	if _, err := c.DnsManage.DeleteDnssec(1, nil); err == nil {
		t.Error("DeleteDnssec without key: expected error")
	}
	if len(*calls) != 0 {
		t.Errorf("expected no requests, got %d", len(*calls))
	}
}
