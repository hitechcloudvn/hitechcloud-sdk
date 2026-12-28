package hitechcloud

// PasskeyV2Resource handles PasskeyV2 endpoints
type PasskeyV2Resource struct {
	client *HTTPClient
}

// GetMfaStatus - Get MFA status
//
// Deprecated: GET passkeyv2/status/{}/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *PasskeyV2Resource) GetMfaStatus(userType string, userId int) (map[string]interface{}, error) {
	return notAvailable("PasskeyV2.GetMfaStatus", "GET passkeyv2/status/{}/{}", "use the client area")
}

// ListCredentials - List credentials
//
// Deprecated: GET passkeyv2/credentials/{}/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *PasskeyV2Resource) ListCredentials(userType string, userId int) (map[string]interface{}, error) {
	return notAvailable("PasskeyV2.ListCredentials", "GET passkeyv2/credentials/{}/{}", "use the client area")
}

// DeleteCredential - Delete credential
//
// Deprecated: POST passkeyv2/credentials/{}/{}/delete is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *PasskeyV2Resource) DeleteCredential(userType string, userId int, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("PasskeyV2.DeleteCredential", "POST passkeyv2/credentials/{}/{}/delete", "use the client area")
}

// SendEmailOtp - Send email OTP
//
// Deprecated: POST passkeyv2/email_otp/send is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *PasskeyV2Resource) SendEmailOtp(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("PasskeyV2.SendEmailOtp", "POST passkeyv2/email_otp/send", "use the client area")
}

// VerifyEmailOtp - Verify email OTP
//
// Deprecated: POST passkeyv2/email_otp/verify is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *PasskeyV2Resource) VerifyEmailOtp(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("PasskeyV2.VerifyEmailOtp", "POST passkeyv2/email_otp/verify", "use the client area")
}

// DisableMfa - Disable MFA
//
// Deprecated: POST passkeyv2/disable/{}/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *PasskeyV2Resource) DisableMfa(userType string, userId int) (map[string]interface{}, error) {
	return notAvailable("PasskeyV2.DisableMfa", "POST passkeyv2/disable/{}/{}", "use the client area")
}
