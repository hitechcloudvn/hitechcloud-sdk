namespace HiTechCloud.SDK

/// HiTechCloudIPAM: IP addresses, subnets, reverse DNS
type IpamResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/htcipam/ips - List IP addresses
    member this.ListIps(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcipam/ips", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcipam/subnets - List subnets
    member this.ListSubnets(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcipam/subnets", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcipam/rdns - List reverse DNS records
    member this.ListRdns(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcipam/rdns", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/htcipam/rdns - Set reverse DNS
    member this.SetRdns(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/htcipam/rdns", defaultArg parameters Map.empty)
        }

