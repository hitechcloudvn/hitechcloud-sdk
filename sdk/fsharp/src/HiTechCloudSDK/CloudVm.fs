namespace HiTechCloud.SDK

/// Cloud Virtual Machine: upgrade, resources, templates, ISO, boot, PXE
type CloudVmResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/upgrade - List resource upgrade options
    member this.GetUpgradeOptions(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/upgrade", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/upgrade - Estimate or request upgrade
    member this.RequestUpgrade(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/upgrade", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/resources - Show available and used resources
    member this.GetResources(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/resources", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/templates/{vmid} - List rebuild templates
    member this.ListRebuildTemplates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/templates/{vmid}", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/usage/memory - Memory usage graph
    member this.GetMemoryUsage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/usage/memory", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vms/{vmid}/images - List ISO images for VM
    member this.ListIsoImages(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vms/{vmid}/images", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/images - Mount/Unmount ISO image
    member this.MountIso(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/images", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/boot - Change boot order
    member this.SetBootOrder(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/boot", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/vms/{vmid}/tuntap - Enable PXE
    member this.EnablePxe(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/vms/{vmid}/tuntap", defaultArg parameters Map.empty)
        }

