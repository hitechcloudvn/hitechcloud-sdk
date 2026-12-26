package hitechcloud

import (
	"os"
	"testing"
)

// TestIntegrationReadOnly runs only when HITECHCLOUD_TOKEN or HITECHCLOUD_USERNAME/PASSWORD are set.
func TestIntegrationReadOnly(t *testing.T) {
	if os.Getenv(EnvToken) == "" && (os.Getenv(EnvUsername) == "" || os.Getenv(EnvPassword) == "") {
		t.Skip("set HITECHCLOUD_TOKEN or HITECHCLOUD_USERNAME/HITECHCLOUD_PASSWORD to run")
	}
	c, err := NewClient()
	if err != nil {
		t.Fatal(err)
	}
	details, err := c.Users.GetDetails()
	if err != nil {
		t.Fatal(err)
	}
	if _, ok := details["client"]; !ok {
		t.Error("details without client")
	}
	for name, call := range map[string]func() (map[string]interface{}, error){
		"service": func() (map[string]interface{}, error) { return c.Services.List(nil) },
		"domain":  func() (map[string]interface{}, error) { return c.Domains.List(nil) },
		"invoice": func() (map[string]interface{}, error) { return c.Billing.ListInvoices(nil) },
		"tickets": func() (map[string]interface{}, error) { return c.Support.ListTickets(nil) },
		"balance": c.Billing.GetBalance,
	} {
		if _, err := call(); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
}
