package hitechcloud

import (
	"fmt"
	"net/url"
)

// DnsManageResource handles DnsManage endpoints
type DnsManageResource struct {
	client *HTTPClient
}

// RegisterNameservers - Register nameservers
func (r *DnsManageResource) RegisterNameservers(domainId int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/domain/%d/reg", domainId), data)
}

// GetRecords - Get DNS records
func (r *DnsManageResource) GetRecords(domainId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/domain/%d/dns", domainId), nil)
}

// CreateRecord - Create DNS record
func (r *DnsManageResource) CreateRecord(domainId int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/domain/%d/dns", domainId), data)
}

// UpdateRecord - Update DNS record
func (r *DnsManageResource) UpdateRecord(domainId int, index int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Put(fmt.Sprintf("/domain/%d/dns/%d", domainId, index), data)
}

// DeleteRecord - Delete DNS record
func (r *DnsManageResource) DeleteRecord(domainId int, index int) (map[string]interface{}, error) {
	return r.client.Delete(fmt.Sprintf("/domain/%d/dns/%d", domainId, index))
}

// GetRecordTypes - Get record types
func (r *DnsManageResource) GetRecordTypes(domainId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/domain/%d/dns/types", domainId), nil)
}

// GetDnssecFlags - Get DNSSEC flags
func (r *DnsManageResource) GetDnssecFlags(domainId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/domain/%d/dnssec/flags", domainId), nil)
}

// GetDnssec - Get DNSSEC records
func (r *DnsManageResource) GetDnssec(domainId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/domain/%d/dnssec", domainId), nil)
}

// CreateDnssec - Create DNSSEC record
func (r *DnsManageResource) CreateDnssec(domainId int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Put(fmt.Sprintf("/domain/%d/dnssec", domainId), data)
}

// DeleteDnssec - Delete DNSSEC record. The key is data["key"] (or data["id"]):
// DELETE /domain/{id}/dnssec/{key}.
func (r *DnsManageResource) DeleteDnssec(domainId int, data map[string]interface{}) (map[string]interface{}, error) {
	key := ""
	for _, k := range []string{"key", "id"} {
		if v, ok := data[k]; ok && v != nil && fmt.Sprint(v) != "" {
			key = fmt.Sprint(v)
			break
		}
	}
	if key == "" {
		return nil, invalidArgument("DnsManage.DeleteDnssec: data[\"key\"] is required")
	}
	return r.client.Delete(fmt.Sprintf("/domain/%d/dnssec/%s", domainId, url.PathEscape(key)))
}
