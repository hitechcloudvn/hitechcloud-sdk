package hitechcloud

// EmailMfaV2Resource handles EmailMfaV2 endpoints
type EmailMfaV2Resource struct {
	client *HTTPClient
}

// GetMfaStatus - Get MFA status
//
// Deprecated: GET email_mfa_v2/status/{}/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *EmailMfaV2Resource) GetMfaStatus(userType string, userId int) (map[string]interface{}, error) {
	return notAvailable("EmailMfaV2.GetMfaStatus", "GET email_mfa_v2/status/{}/{}", "use the client area")
}

// SendCode - Send code
//
// Deprecated: POST email_mfa_v2/send is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *EmailMfaV2Resource) SendCode(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("EmailMfaV2.SendCode", "POST email_mfa_v2/send", "use the client area")
}

// VerifyCode - Verify code
//
// Deprecated: POST email_mfa_v2/verify is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *EmailMfaV2Resource) VerifyCode(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("EmailMfaV2.VerifyCode", "POST email_mfa_v2/verify", "use the client area")
}

// ListActiveCodes - List active codes
//
// Deprecated: GET email_mfa_v2/list/{}/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *EmailMfaV2Resource) ListActiveCodes(userType string, userId int) (map[string]interface{}, error) {
	return notAvailable("EmailMfaV2.ListActiveCodes", "GET email_mfa_v2/list/{}/{}", "use the client area")
}

// RevokeAllCodes - Revoke all codes
//
// Deprecated: POST email_mfa_v2/revokeall is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *EmailMfaV2Resource) RevokeAllCodes(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("EmailMfaV2.RevokeAllCodes", "POST email_mfa_v2/revokeall", "use the client area")
}

// DisableMfa - Disable MFA
//
// Deprecated: POST email_mfa_v2/disable is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *EmailMfaV2Resource) DisableMfa() (map[string]interface{}, error) {
	return notAvailable("EmailMfaV2.DisableMfa", "POST email_mfa_v2/disable", "use the client area")
}
