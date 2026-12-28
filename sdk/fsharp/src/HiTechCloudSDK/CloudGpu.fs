namespace HiTechCloud.SDK

/// Cloud GPU: GPU instance management
type CloudGpuResource(httpClient: HttpClient) =

    /// PUT /api/service/{id}/vms/reboot - Reboot virtual server
    member this.Reboot(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/service/{id}/vms/reboot", defaultArg parameters Map.empty)
        }

    /// PUT /api/service/{id}/vms/stop - Stop virtual server
    member this.Stop(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/service/{id}/vms/stop", defaultArg parameters Map.empty)
        }

    /// PUT /api/service/{id}/vms/start - Start virtual server
    member this.Start(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/service/{id}/vms/start", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/firewall - Get firewall rules
    member this.GetFirewallRules(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/firewall", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/firewall - Add firewall rules
    member this.AddFirewallRules(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/firewall", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{id}/vms/firewall/{position} - Remove firewall rule
    member this.RemoveFirewallRule(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/service/{id}/vms/firewall/{position}", defaultArg parameters Map.empty)
        }

