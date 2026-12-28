namespace HiTechCloud.SDK

/// Services: list, details, cancel, renew, billing cycle
type ServicesResource(httpClient: HttpClient) =

    /// GET /api/service - List all services
    member this.List(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id} - Return service details
    member this.Get(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/methods - List methods available for service
    member this.ListMethods(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/methods", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/cancel - Request service cancellation
    member this.Cancel(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/cancel", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/label - Show current service label
    member this.GetLabel(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/label", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/label - Set new custom label
    member this.SetLabel(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/label", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/renew - Generate renewal invoice
    member this.Renew(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/renew", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/cycle - Get billing cycle options
    member this.ListBillingCycles(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/cycle", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/cycle - Change billing cycle
    member this.ChangeBillingCycle(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/cycle", defaultArg parameters Map.empty)
        }

