namespace HiTechCloud.SDK

/// Service Status: list and manage service statuses
type ServiceStatusResource(httpClient: HttpClient) =

    /// GET /api/statuses - Returns a list of all statuses
    member this.List(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/statuses", defaultArg parameters Map.empty)
        }

    /// PUT /api/statuses/{id} - Returns details of status
    member this.Get(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/statuses/{id}", defaultArg parameters Map.empty)
        }

