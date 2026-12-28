namespace HiTechCloud.SDK

/// EmailMfaV2: email-based MFA management
type EmailMfaV2Resource(httpClient: HttpClient) =

    /// GET /api/email_mfa_v2/status/{user_type}/{user_id} - Get MFA status
    member this.GetMfaStatus(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET email_mfa_v2/status/{user_type}/{user_id} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/email_mfa_v2/send - Send one-time code
    member this.SendCode(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST email_mfa_v2/send (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/email_mfa_v2/verify - Verify one-time code
    member this.VerifyCode(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST email_mfa_v2/verify (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/email_mfa_v2/list/{user_type}/{user_id} - List active codes
    member this.ListActiveCodes(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET email_mfa_v2/list/{user_type}/{user_id} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/email_mfa_v2/revokeall - Revoke all active codes
    member this.RevokeAllCodes(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST email_mfa_v2/revokeall (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/email_mfa_v2/disable - Disable MFA entirely
    member this.DisableMfa(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST email_mfa_v2/disable (use the client area)") : System.Text.Json.JsonElement)
        }

