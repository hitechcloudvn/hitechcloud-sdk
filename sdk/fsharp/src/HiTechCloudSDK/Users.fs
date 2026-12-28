namespace HiTechCloud.SDK

/// User Profile: view/update account details, logs
type UsersResource(httpClient: HttpClient) =

    /// GET /api/details - Return registration details for my account
    member this.GetDetails(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/details", defaultArg parameters Map.empty)
        }

    /// PUT /api/details - Update registration details
    member this.UpdateDetails(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/details", defaultArg parameters Map.empty)
        }

    /// GET /api/logs - Returns logs from history
    member this.GetLogs(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/logs", defaultArg parameters Map.empty)
        }

