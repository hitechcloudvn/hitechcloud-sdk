namespace HiTechCloud.SDK

/// Account Authentication: login, logout, token refresh, signup, password reset
type AuthResource(httpClient: HttpClient) =

    /// POST /api/login - Authenticate and obtain access token
    member this.Login(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/login", defaultArg parameters Map.empty)
        }

    /// POST /api/logout - Invalidate current access token
    member this.Logout(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/logout", defaultArg parameters Map.empty)
        }

    /// POST /api/token - Generate new token using refresh token
    member this.RefreshToken(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/token", defaultArg parameters Map.empty)
        }

    /// POST /api/revoke - Invalidate authorization and refresh token
    member this.RevokeToken(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/revoke", defaultArg parameters Map.empty)
        }

    /// POST /api/passwordreset - Request password reset email
    member this.PasswordReset(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/passwordreset", defaultArg parameters Map.empty)
        }

    /// POST /api/signup - Create new account
    member this.Signup(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/signup", defaultArg parameters Map.empty)
        }

