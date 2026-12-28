namespace HiTechCloud.SDK

/// Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token
type ProxmoxBackupResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/pbs - Get backup connection info
    member this.GetConnectionInfo(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/pbs/credentials - Get backup credentials
    member this.GetCredentials(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/pbs/usage - Get backup usage
    member this.GetUsage(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/pbs/metrics - Get backup metrics
    member this.GetMetrics(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/pbs/snapshots - List snapshots
    member this.ListSnapshots(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)") : System.Text.Json.JsonElement)
        }

    /// GET /api/service/{id}/pbs/groups - List backup groups
    member this.ListGroups(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/service/{id}/pbs/password - Change backup password
    member this.ChangePassword(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)") : System.Text.Json.JsonElement)
        }

    /// POST /api/service/{id}/pbs/token - Rotate API token
    member this.RotateToken(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)") : System.Text.Json.JsonElement)
        }

    /// DELETE /api/service/{id}/pbs/token - Revoke API token
    member this.RevokeToken(?parameters: Map<string, string>) =
        async {
            return (raise (EndpointNotAvailableException "not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)") : System.Text.Json.JsonElement)
        }

