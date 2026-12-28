namespace HiTechCloud.SDK

/// Bare Metal & Colocation: reinstall, diagnostics, rescue, server info, IPs, VLANs, power
type BareMetalResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/reinstall/templates - List OS templates and recipes
    member this.ListReinstallTemplates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/reinstall/templates", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/diag/cancel - Cancel diagnostics operation
    member this.CancelDiagnostics(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/diag/cancel", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/diag/templates - List diagnostics templates
    member this.ListDiagnosticsTemplates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/diag/templates", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/diag - Show diagnostic operation status
    member this.GetDiagnosticsStatus(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/diag", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/diag - Start new diagnostic operation
    member this.RunDiagnostics(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/diag", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/rescue/templates - List rescue templates
    member this.ListRescueTemplates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/rescue/templates", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/rescue - Show rescue operation status
    member this.GetRescueStatus(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/rescue", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/rescue - Start rescue operation
    member this.Rescue(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/rescue", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/rescue/cancel - Cancel rescue operation
    member this.CancelRescue(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/rescue/cancel", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/info - Get server hardware and OS details
    member this.GetServerInfo(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/info", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/hostname - Update server hostname
    member this.UpdateHostname(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/hostname", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/ips - List server IPs
    member this.ListIps(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/ips", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/ips - Add new IP to server
    member this.AddIp(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/ips", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/vlans - List available VLANs
    member this.ListVlans(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/vlans", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/ips/{ip} - Get IP details
    member this.GetIpDetails(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/ips/{ip}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/ips/{ip} - Edit IP
    member this.EditIp(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/ips/{ip}", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/reinstall - Return installation options
    member this.GetReinstallDetails(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/reinstall", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/reinstall - Reinstall server
    member this.Reinstall(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/reinstall", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/status - Return server power status
    member this.GetStatus(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/status", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/{action} (action: poweron, poweroff, reboot) - Power action (start/stop/reboot/reset/shutdown)
    member this.PowerAction(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/{action}", defaultArg parameters Map.empty)
        }

    /// GET /api/serverstock - List servers in stock
    member this.ListServersInStock(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/serverstock", defaultArg parameters Map.empty)
        }

