namespace HiTechCloud.SDK

/// Collocation Services: PDU port management
type CollocationResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/pdu - List PDU ports assigned to service
    member this.ListPduPorts(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/pdu", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/pdu/{port} - Get PDU port/outlet state
    member this.GetPduPortState(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/pdu/{port}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/pdu/{port} - Set PDU port/outlet state
    member this.SetPduPortStatus(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/pdu/{port}", defaultArg parameters Map.empty)
        }

