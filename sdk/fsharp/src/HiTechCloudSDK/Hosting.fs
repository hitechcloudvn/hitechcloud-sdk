namespace HiTechCloud.SDK

/// Hosting Services: reinstall, status, bandwidth, reset
type HostingResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/reinstall - Return installation options
    member this.GetReinstallDetails(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/reinstall", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/reinstall - Reinstall server
    member this.Reinstall(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/reinstall", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/status - Return server power status
    member this.GetStatus(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/status", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/bandwidth - Return bandwidth usage graphs
    member this.GetBandwidthGraphs(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/bandwidth", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/bandwidth - Return bandwidth usage and billing
    member this.GetBandwidthUsage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/bandwidth", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/reset - Reset server
    member this.Reset(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/reset", defaultArg parameters Map.empty)
        }

