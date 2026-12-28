package hitechcloud

// VNeIdeKycResource handles VNeIdeKyc endpoints
type VNeIdeKycResource struct {
	client *HTTPClient
}

// StartPersonalEkyc - Start personal eKYC
//
// Deprecated: GET vneidekyc/ekyc/session is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) StartPersonalEkyc(params map[string]string) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.StartPersonalEkyc", "GET vneidekyc/ekyc/session", "use the client area")
}

// GetEkycSession - Get eKYC session
//
// Deprecated: GET vneidekyc/ekyc/session/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) GetEkycSession(sessionHash string) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.GetEkycSession", "GET vneidekyc/ekyc/session/{}", "use the client area")
}

// ListClientSessions - List client sessions
//
// Deprecated: GET vneidekyc/ekyc/list/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) ListClientSessions(clientId int) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.ListClientSessions", "GET vneidekyc/ekyc/list/{}", "use the client area")
}

// UploadFile - Upload file
//
// Deprecated: POST vneidekyc/ekyc/{}/upload is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) UploadFile(sessionHash string, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.UploadFile", "POST vneidekyc/ekyc/{}/upload", "use the client area")
}

// SubmitEkyc - Submit eKYC
//
// Deprecated: POST vneidekyc/ekyc/{}/submit is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) SubmitEkyc(sessionHash string, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.SubmitEkyc", "POST vneidekyc/ekyc/{}/submit", "use the client area")
}

// CancelSession - Cancel session
//
// Deprecated: POST vneidekyc/ekyc/{}/cancel is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) CancelSession(sessionHash string) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.CancelSession", "POST vneidekyc/ekyc/{}/cancel", "use the client area")
}

// AcceptEkyc - Accept eKYC
//
// Deprecated: POST vneidekyc/ekyc/{}/accept is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) AcceptEkyc(sessionHash string) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.AcceptEkyc", "POST vneidekyc/ekyc/{}/accept", "use the client area")
}

// RejectEkyc - Reject eKYC
//
// Deprecated: POST vneidekyc/ekyc/{}/reject is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) RejectEkyc(sessionHash string, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.RejectEkyc", "POST vneidekyc/ekyc/{}/reject", "use the client area")
}

// LookupOrganization - Lookup organization
//
// Deprecated: POST vneidekyc/org/lookup is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) LookupOrganization(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.LookupOrganization", "POST vneidekyc/org/lookup", "use the client area")
}

// StartOrgVerification - Start org verification
//
// Deprecated: POST vneidekyc/org/start is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) StartOrgVerification(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.StartOrgVerification", "POST vneidekyc/org/start", "use the client area")
}

// GetOrganization - Get organization
//
// Deprecated: GET vneidekyc/org/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) GetOrganization(orgHash string) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.GetOrganization", "GET vneidekyc/org/{}", "use the client area")
}

// AcceptOrganization - Accept organization
//
// Deprecated: POST vneidekyc/org/{}/accept is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) AcceptOrganization(orgHash string) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.AcceptOrganization", "POST vneidekyc/org/{}/accept", "use the client area")
}

// RejectOrganization - Reject organization
//
// Deprecated: POST vneidekyc/org/{}/reject is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) RejectOrganization(orgHash string, data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.RejectOrganization", "POST vneidekyc/org/{}/reject", "use the client area")
}

// UploadSignedPdf - Upload signed PDF
//
// Deprecated: POST vneidekyc/pdf/upload is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) UploadSignedPdf(data map[string]interface{}) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.UploadSignedPdf", "POST vneidekyc/pdf/upload", "use the client area")
}

// GetSignedPdf - Get signed PDF
//
// Deprecated: GET vneidekyc/pdf/{} is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) GetSignedPdf(pdfHash string) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.GetSignedPdf", "GET vneidekyc/pdf/{}", "use the client area")
}

// GetClientStatus - Get client status
//
// Deprecated: GET vneidekyc/client/{}/status is not part of the HiTechCloud User API; this method
// returns an *EndpointNotAvailableError (errors.Is(err, ErrEndpointNotAvailable)) without sending a request.
func (r *VNeIdeKycResource) GetClientStatus(clientId int) (map[string]interface{}, error) {
	return notAvailable("VNeIdeKyc.GetClientStatus", "GET vneidekyc/client/{}/status", "use the client area")
}
