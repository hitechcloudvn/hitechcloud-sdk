namespace HiTechCloud.SDK

/// PasskeyV2: passkey-based MFA management
type PasskeyV2Resource(httpClient: HttpClient) =

    /// GET /api/passkeyv2/status/{user_type}/{user_id} - Get MFA status
    member this.GetMfaStatus(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET passkeyv2/status/{user_type}/{user_id} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/passkeyv2/credentials/{user_type}/{user_id} - List passkey credentials
    member this.ListCredentials(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET passkeyv2/credentials/{user_type}/{user_id} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/passkeyv2/credentials/{user_type}/{user_id}/delete - Delete credential
    member this.DeleteCredential(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST passkeyv2/credentials/{user_type}/{user_id}/delete (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/passkeyv2/email_otp/send - Send email OTP
    member this.SendEmailOtp(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST passkeyv2/email_otp/send (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/passkeyv2/email_otp/verify - Verify email OTP
    member this.VerifyEmailOtp(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST passkeyv2/email_otp/verify (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/passkeyv2/disable/{user_type}/{user_id} - Disable MFA
    member this.DisableMfa(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST passkeyv2/disable/{user_type}/{user_id} (use the client area)") : System.Text.Json.JsonElement)
        }

