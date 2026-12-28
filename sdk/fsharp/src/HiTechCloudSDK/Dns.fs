namespace HiTechCloud.SDK

/// DNS: zones and records management for services
type DnsResource(httpClient: HttpClient) =

    /// GET /api/dns - List all DNS zones
    member this.List(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/dns", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{service_id}/dns - List DNS zones for service
    member this.ListForService(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{service_id}/dns", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{service_id}/dns - Create DNS zone
    member this.AddZone(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{service_id}/dns", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{service_id}/dns/{zone_id} - Get DNS zone details
    member this.GetZone(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{service_id}/dns/{zone_id}", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{service_id}/dns/{zone_id} - Remove DNS zone
    member this.DeleteZone(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/service/{service_id}/dns/{zone_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{service_id}/dns/{zone_id}/records - Add DNS record
    member this.AddRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{service_id}/dns/{zone_id}/records", defaultArg parameters Map.empty)
        }

    /// PUT /api/service/{service_id}/dns/{zone_id}/records/{record_id} - Edit DNS record
    member this.EditRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/service/{service_id}/dns/{zone_id}/records/{record_id}", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{service_id}/dns/{zone_id}/records/{record_id} - Remove DNS record
    member this.DeleteRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/service/{service_id}/dns/{zone_id}/records/{record_id}", defaultArg parameters Map.empty)
        }

