namespace HiTechCloud.SDK

/// Cloud Instance: full VM lifecycle management
type CloudInstanceResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/vms - List virtual servers
    member this.ListVms(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms - Create new virtual server
    member this.CreateVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid} - Get VM details
    member this.GetVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{id}/vms/{vmid} - Remove virtual server
    member this.DestroyVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/service/{id}/vms/{vmid}", defaultArg parameters Map.empty)
        }

    /// PUT /api/service/{id}/vms/{vmid} - Edit/resize virtual server
    member this.ResizeVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/service/{id}/vms/{vmid}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/stop - Stop virtual server
    member this.StopVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/stop", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/start - Start virtual server
    member this.StartVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/start", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/reboot - Reboot virtual server
    member this.RebootVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/reboot", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/resetpwd - Reset root password
    member this.ResetPassword(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/resetpwd", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/rebuild - Rebuild server
    member this.RebuildVm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/rebuild", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/ips - List IPs assigned to VM
    member this.ListVmIps(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/ips", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/ips - Assign IP to VM
    member this.AssignIp(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/ips (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/vms/{vmid}/interfaces - List network interfaces
    member this.ListInterfaces(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/interfaces", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/usage/cpu - CPU usage graph
    member this.GetCpuUsage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/usage/cpu", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/usage/net - Network usage graph
    member this.GetNetworkUsage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/usage/net", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/usage/disk - Disk usage graph
    member this.GetDiskUsage(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/usage/disk (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/vms/{vmid}/storage - List disks attached to VM
    member this.ListDisks(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/storage (use the client area)") : System.Text.Json.JsonElement)
        }

    /// PUT /api/service/{id}/vms/{vmid}/storage/{diskid} - Resize disk
    member this.ResizeDisk(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: PUT service/{id}/vms/{vmid}/storage/{diskid} (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/images - List ISO images
    member this.ListIsoImages(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/images (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/service/{id}/images - Add ISO image
    member this.AddIsoImage(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST service/{id}/images (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/vms/{vmid}/ips (iface as query) - List available IPs
    member this.ListAvailableIps(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/ips", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{id}/vms/{vmid}/ips/{ipid} - Remove IP from VM
    member this.RemoveIp(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: DELETE service/{id}/vms/{vmid}/ips/{ipid} (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/vms/{vmid}/rdns - Get reverse DNS entries
    member this.GetRdns(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))") : System.Text.Json.JsonElement)
        }

    /// POST /api/service/{id}/vms/{vmid}/rdns - Update reverse DNS entries
    member this.UpdateRdns(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))") : System.Text.Json.JsonElement)
        }

    /// POST /api/service/{id}/vms/{vmid}/rebuild_network - Rebuild network
    member this.RebuildNetwork(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rebuild_network (use the client area)") : System.Text.Json.JsonElement)
        }

