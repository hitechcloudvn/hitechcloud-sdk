package hitechcloud

// ProxmoxBackupResource handles ProxmoxBackup endpoints
type ProxmoxBackupResource struct {
	client *HTTPClient
}

// GetConnectionInfo - Get connection info
//
// Deprecated: GET service/{id}/pbs is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) GetConnectionInfo(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.GetConnectionInfo", "GET service/{id}/pbs", "use the client area")
}

// GetCredentials - Get credentials
//
// Deprecated: GET service/{id}/pbs/credentials is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) GetCredentials(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.GetCredentials", "GET service/{id}/pbs/credentials", "use the client area")
}

// GetUsage - Get usage
//
// Deprecated: GET service/{id}/pbs/usage is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) GetUsage(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.GetUsage", "GET service/{id}/pbs/usage", "use the client area")
}

// GetMetrics - Get metrics
//
// Deprecated: GET service/{id}/pbs/metrics is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) GetMetrics(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.GetMetrics", "GET service/{id}/pbs/metrics", "use the client area")
}

// ListSnapshots - List snapshots
//
// Deprecated: GET service/{id}/pbs/snapshots is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) ListSnapshots(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.ListSnapshots", "GET service/{id}/pbs/snapshots", "use the client area")
}

// ListGroups - List groups
//
// Deprecated: GET service/{id}/pbs/groups is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) ListGroups(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.ListGroups", "GET service/{id}/pbs/groups", "use the client area")
}

// ChangePassword - Change password
//
// Deprecated: POST service/{id}/pbs/password is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) ChangePassword(serviceId int, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.ChangePassword", "POST service/{id}/pbs/password", "use the client area")
}

// RotateToken - Rotate token
//
// Deprecated: POST service/{id}/pbs/token is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) RotateToken(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.RotateToken", "POST service/{id}/pbs/token", "use the client area")
}

// RevokeToken - Revoke token
//
// Deprecated: DELETE service/{id}/pbs/token is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *ProxmoxBackupResource) RevokeToken(serviceId int) (map[string]interface{}, error) {
	return notAvailable("ProxmoxBackup.RevokeToken", "DELETE service/{id}/pbs/token", "use the client area")
}
