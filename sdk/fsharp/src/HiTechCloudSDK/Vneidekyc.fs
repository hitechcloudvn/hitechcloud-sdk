namespace HiTechCloud.SDK

/// VNeIDEKYC: eKYC identity verification and organization verification
type VNeIdeKycResource(httpClient: HttpClient) =

    /// GET /api/vneidekyc/ekyc/session - Start personal eKYC session
    member this.StartPersonalEkyc(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/vneidekyc/ekyc/session/{session_hash} - Get eKYC session
    member this.GetEkycSession(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session/{session_hash} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/vneidekyc/ekyc/list/{client_id} - List client eKYC sessions
    member this.ListClientSessions(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET vneidekyc/ekyc/list/{client_id} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/ekyc/{session_hash}/upload - Upload eKYC file
    member this.UploadFile(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/upload (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/ekyc/{session_hash}/submit - Submit eKYC
    member this.SubmitEkyc(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/submit (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/ekyc/{session_hash}/cancel - Cancel eKYC session
    member this.CancelSession(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/cancel (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/ekyc/{session_hash}/accept - Admin: accept eKYC
    member this.AcceptEkyc(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/accept (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/ekyc/{session_hash}/reject - Admin: reject eKYC
    member this.RejectEkyc(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/reject (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/org/lookup - Organization tax code lookup
    member this.LookupOrganization(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/org/lookup (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/org/start - Start organization verification
    member this.StartOrgVerification(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/org/start (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/vneidekyc/org/{org_hash} - Get organization record
    member this.GetOrganization(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET vneidekyc/org/{org_hash} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/org/{org_hash}/accept - Admin: accept organization
    member this.AcceptOrganization(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/accept (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/org/{org_hash}/reject - Admin: reject organization
    member this.RejectOrganization(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/reject (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/vneidekyc/pdf/upload - Upload signed PDF
    member this.UploadSignedPdf(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST vneidekyc/pdf/upload (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/vneidekyc/pdf/{pdf_hash} - Get signed PDF record
    member this.GetSignedPdf(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET vneidekyc/pdf/{pdf_hash} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/vneidekyc/client/{client_id}/status - Client verification status
    member this.GetClientStatus(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET vneidekyc/client/{client_id}/status (use the client area)") : System.Text.Json.JsonElement)
        }

