namespace HiTechCloud.SDK

/// Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces
type CloudServiceResource(httpClient: HttpClient) =

    /// POST /api/service/{id}/vms/{vmid}/shutdown - Perform graceful shutdown
    member this.ShutdownVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/shutdown", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/reset - Reset virtual server power
    member this.ResetVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/reset", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/hostname - Update VM hostname
    member this.ChangeHostname(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/hostname (use the Bare Metal update-hostname call (service/{id}/hostname))") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/vms/{vmid}/ippool - List IP pools
    member this.ListIpPools(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/ippool", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/ippool/{pool} - Allocate new IP
    member this.AllocateIp(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/ippool/{pool}", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/networks - List available networks
    member this.ListNetworks(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/networks", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/interfaces - Add network interface
    member this.AddInterface(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/interfaces", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/interfaces/{iface} - Get interface details
    member this.GetInterface(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/interfaces/{iface}", defaultArg parameters Map.empty)
        }

    /// PUT /api/service/{id}/vms/{vmid}/interfaces/{iface} - Update interface
    member this.UpdateInterface(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/service/{id}/vms/{vmid}/interfaces/{iface}", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{id}/vms/{vmid}/interfaces/{iface} - Remove interface
    member this.RemoveInterface(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/service/{id}/vms/{vmid}/interfaces/{iface}", defaultArg parameters Map.empty)
        }

