namespace HiTechCloud.SDK

/// DNS Manage: domain DNS records, DNSSEC, nameserver registration
type DnsManageResource(httpClient: HttpClient) =

    /// GET /api/domain/{id}/dns - List DNS records
    member this.GetRecords(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/dns", defaultArg parameters Map.empty)
        }

    /// POST /api/domain/{id}/dns - Create DNS record
    member this.CreateRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/domain/{id}/dns", defaultArg parameters Map.empty)
        }

    /// PUT /api/domain/{id}/dns/{index} - Update DNS record
    member this.UpdateRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/domain/{id}/dns/{index}", defaultArg parameters Map.empty)
        }

    /// DELETE /api/domain/{id}/dns/{index} - Remove DNS record
    member this.DeleteRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/domain/{id}/dns/{index}", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/dns/types - List supported record types
    member this.GetRecordTypes(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/dns/types", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/dnssec/flags - Get available DNSSEC flags
    member this.GetDnssecFlags(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/dnssec/flags", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/dnssec - Get DNSSEC records
    member this.GetDnssecRecords(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/dnssec", defaultArg parameters Map.empty)
        }

    /// PUT /api/domain/{id}/dnssec - Create DNSSEC record
    member this.CreateDnssecRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/domain/{id}/dnssec", defaultArg parameters Map.empty)
        }

    /// DELETE /api/domain/{id}/dnssec/{key} - Remove DNSSEC record
    member this.DeleteDnssecRecord(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/domain/{id}/dnssec/{key}", defaultArg parameters Map.empty)
        }

    /// POST /api/domain/{id}/reg - Register domain nameserver
    member this.RegisterNameserver(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/domain/{id}/reg", defaultArg parameters Map.empty)
        }

