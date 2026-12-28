namespace HiTechCloud.SDK

/// Virtualizor: VPS management via Virtualizor panel
type VirtualizorResource(httpClient: HttpClient) =

    /// POST /api/service/{id}/vms/{vmid}/suspend - Suspend virtual server
    member this.Suspend(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/suspend", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/unsuspend - Unsuspend virtual server
    member this.Unsuspend(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/unsuspend", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/rebuild - List rebuild templates
    member this.ListRebuildTemplates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/rebuild", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/addsshkey - Change SSH key
    member this.ChangeSshKey(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/addsshkey", defaultArg parameters Map.empty)
        }

