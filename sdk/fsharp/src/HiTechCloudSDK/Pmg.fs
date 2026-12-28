namespace HiTechCloud.SDK

/// HiTechCloudPMG: mail filtering configuration and management
type PmgResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/htcpmg/config - Get mail filtering configuration
    member this.GetConfig(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpmg/config", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/htcpmg/domains - Add a domain
    member this.AddDomain(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/htcpmg/domains", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/htcpmg/transport - Set target mail server
    member this.SetTransport(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/htcpmg/transport", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcpmg/stats - Get mail statistics
    member this.GetStats(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpmg/stats", defaultArg parameters Map.empty)
        }

