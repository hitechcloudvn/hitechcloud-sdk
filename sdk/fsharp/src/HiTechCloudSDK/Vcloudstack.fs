namespace HiTechCloud.SDK

/// vCloudStack Public Cloud: rescue, unrescue, console, usage
type VCloudStackResource(httpClient: HttpClient) =

    /// POST /api/service/{id}/vms/{vmid}/rescue - Reboot VM into rescue mode
    member this.RescueVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/rescue", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/unrescue - Disable rescue mode
    member this.UnrescueVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/unrescue", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/console - Get VM console
    member this.GetConsole(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/console", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/usage - Get VM usage details
    member this.GetUsage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/usage", defaultArg parameters Map.empty)
        }

