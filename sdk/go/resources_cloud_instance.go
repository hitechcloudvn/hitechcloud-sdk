package hitechcloud

import "fmt"

// CloudInstanceResource handles CloudInstance endpoints
type CloudInstanceResource struct {
	client *HTTPClient
}

// List - List VMs
func (r *CloudInstanceResource) List(serviceId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/service/%d/vms", serviceId), nil)
}

// Create - Create VM
func (r *CloudInstanceResource) Create(serviceId int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/service/%d/vms", serviceId), data)
}

// Get - Get VM
func (r *CloudInstanceResource) Get(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/service/%d/vms/%d", serviceId, vmId), nil)
}

// Delete - Delete VM
func (r *CloudInstanceResource) Delete(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Delete(fmt.Sprintf("/service/%d/vms/%d", serviceId, vmId))
}

// Update - Update VM
func (r *CloudInstanceResource) Update(serviceId int, vmId int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Put(fmt.Sprintf("/service/%d/vms/%d", serviceId, vmId), data)
}

// Stop - Stop VM
func (r *CloudInstanceResource) Stop(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/service/%d/vms/%d/stop", serviceId, vmId), nil)
}

// Start - Start VM
func (r *CloudInstanceResource) Start(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/service/%d/vms/%d/start", serviceId, vmId), nil)
}

// Reboot - Reboot VM
func (r *CloudInstanceResource) Reboot(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/service/%d/vms/%d/reboot", serviceId, vmId), nil)
}

// ResetPassword - Reset password
func (r *CloudInstanceResource) ResetPassword(serviceId int, vmId int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/service/%d/vms/%d/resetpwd", serviceId, vmId), data)
}

// Rebuild - Rebuild VM
func (r *CloudInstanceResource) Rebuild(serviceId int, vmId int, data map[string]interface{}) (map[string]interface{}, error) {
	return r.client.Post(fmt.Sprintf("/service/%d/vms/%d/rebuild", serviceId, vmId), data)
}

// ListIps - List VM IPs
func (r *CloudInstanceResource) ListIps(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/service/%d/vms/%d/ips", serviceId, vmId), nil)
}

// AddIp - Add IP
//
// Deprecated: POST service/{id}/vms/{}/ips is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) AddIp(serviceId int, vmId int, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.AddIp", "POST service/{id}/vms/{}/ips", "IPs are listed with CloudInstance.ListIps; add/remove them in the client area")
}

// ListInterfaces - List interfaces
func (r *CloudInstanceResource) ListInterfaces(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/service/%d/vms/%d/interfaces", serviceId, vmId), nil)
}

// GetCpuUsage - Get CPU usage
func (r *CloudInstanceResource) GetCpuUsage(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/service/%d/vms/%d/usage/cpu", serviceId, vmId), nil)
}

// GetNetUsage - Get network usage
func (r *CloudInstanceResource) GetNetUsage(serviceId int, vmId int) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/service/%d/vms/%d/usage/net", serviceId, vmId), nil)
}

// GetDiskUsage - Get disk usage
//
// Deprecated: GET service/{id}/vms/{}/usage/disk is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) GetDiskUsage(serviceId int, vmId int) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.GetDiskUsage", "GET service/{id}/vms/{}/usage/disk", "use the client area")
}

// ListStorage - List storage
//
// Deprecated: GET service/{id}/vms/{}/storage is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) ListStorage(serviceId int, vmId int) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.ListStorage", "GET service/{id}/vms/{}/storage", "use the client area")
}

// ResizeStorage - Resize storage
//
// Deprecated: PUT service/{id}/vms/{}/storage/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) ResizeStorage(serviceId int, vmId int, diskId int, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.ResizeStorage", "PUT service/{id}/vms/{}/storage/{}", "use the client area")
}

// ListImages - List images
//
// Deprecated: GET service/{id}/images is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) ListImages(serviceId int) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.ListImages", "GET service/{id}/images", "use the client area")
}

// CreateImage - Create image
//
// Deprecated: POST service/{id}/images is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) CreateImage(serviceId int, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.CreateImage", "POST service/{id}/images", "use the client area")
}

// GetInterfaceIps - Get interface IPs: GET /service/{id}/vms/{vmid}/ips?iface={iface}
func (r *CloudInstanceResource) GetInterfaceIps(serviceId int, vmId int, iface string) (map[string]interface{}, error) {
	return r.client.Get(fmt.Sprintf("/service/%d/vms/%d/ips", serviceId, vmId), map[string]string{"iface": iface})
}

// DeleteIp - Delete IP
//
// Deprecated: DELETE service/{id}/vms/{}/ips/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) DeleteIp(serviceId int, vmId int, ipId int) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.DeleteIp", "DELETE service/{id}/vms/{}/ips/{}", "IPs are listed with CloudInstance.ListIps; add/remove them in the client area")
}

// GetRdns - Get rDNS
//
// Deprecated: GET service/{id}/vms/{}/rdns is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) GetRdns(serviceId int, vmId int) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.GetRdns", "GET service/{id}/vms/{}/rdns", "use NetworkServices.GetRdns/SetRdns (service/{id}/rdns)")
}

// SetRdns - Set rDNS
//
// Deprecated: POST service/{id}/vms/{}/rdns is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) SetRdns(serviceId int, vmId int, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.SetRdns", "POST service/{id}/vms/{}/rdns", "use NetworkServices.GetRdns/SetRdns (service/{id}/rdns)")
}

// RebuildNetwork - Rebuild network
//
// Deprecated: POST service/{id}/vms/{}/rebuild_network is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *CloudInstanceResource) RebuildNetwork(serviceId int, vmId int) (map[string]interface{}, error) {
	return notAvailable("CloudInstance.RebuildNetwork", "POST service/{id}/vms/{}/rebuild_network", "use the client area")
}
