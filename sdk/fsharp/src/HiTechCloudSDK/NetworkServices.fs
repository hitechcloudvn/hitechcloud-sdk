namespace HiTechCloud.SDK

/// Network Services: IP addresses and reverse DNS for services
type NetworkServicesResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/ip - List Service IP Addresses
    member this.ListIps(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/ip", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/rdns - Get reverse DNS entries
    member this.GetRdns(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/rdns", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/rdns - Update reverse DNS entries
    member this.UpdateRdns(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/rdns", defaultArg parameters Map.empty)
        }

