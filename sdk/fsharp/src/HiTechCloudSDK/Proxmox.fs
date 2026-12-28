namespace HiTechCloud.SDK

/// HiTechCloudProxmox: machine status, power, VMs, IPs, backups, snapshots, bandwidth
type ProxmoxResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/htcpve/status - Get machine status
    member this.GetStatus(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpve/status", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/htcpve/power - Power action (start/stop/shutdown/reboot/reset)
    member this.PowerAction(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/htcpve/power", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcpve/vms - List machines
    member this.ListVms(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpve/vms", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcpve/ips - List addresses
    member this.ListIps(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpve/ips", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/htcpve/rdns - Set reverse DNS
    member this.SetRdns(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/htcpve/rdns", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcpve/backups - List backups
    member this.ListBackups(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpve/backups", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/htcpve/backups - Create backup
    member this.CreateBackup(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/htcpve/backups", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcpve/snapshots - List snapshots
    member this.ListSnapshots(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpve/snapshots", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/htcpve/snapshots - Create snapshot
    member this.CreateSnapshot(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/htcpve/snapshots", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/htcpve/usage - Get bandwidth usage
    member this.GetBandwidthUsage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/htcpve/usage", defaultArg parameters Map.empty)
        }

