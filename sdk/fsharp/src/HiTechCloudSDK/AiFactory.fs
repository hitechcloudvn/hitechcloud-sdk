namespace HiTechCloud.SDK

/// HiTechCloud AI Factory: templates, instances, SSH keys, volumes, clusters
type AiFactoryResource(httpClient: HttpClient) =

    /// GET /api/service/{id}/templates - List templates
    member this.ListTemplates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/templates", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/templates - Save a template
    member this.SaveTemplate(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/templates", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/hitechcloud/mode - Get provisioning mode
    member this.GetProvisioningMode(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/hitechcloud/mode", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/hitechcloud/examples - Get JSON examples
    member this.GetJsonExamples(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/hitechcloud/examples", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/hitechcloud/schema - Get API schema
    member this.GetApiSchema(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/hitechcloud/schema", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/instances - List all GPU instances
    member this.ListInstances(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/instances", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/instances - Create a GPU instance
    member this.CreateInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/instances", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/instances/types - List available GPU instance types
    member this.ListInstanceTypes(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/instances/types", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/instances/{instance_id} - Get instance details
    member this.GetInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/instances/{instance_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/instances/{instance_id}/update - Update instance
    member this.UpdateInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/instances/{instance_id}/update", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/instances/{instance_id}/restart - Restart instance
    member this.RestartInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/instances/{instance_id}/restart", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/instances/{instance_id}/delete - Delete instance
    member this.DeleteInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/instances/{instance_id}/delete", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/instance - Get service instance
    member this.GetServiceInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/instance", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/instance/sync - Synchronize service resource
    member this.SyncServiceInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/instance/sync", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/instance/restart - Restart service instance
    member this.RestartServiceInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/instance/restart", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/instance/update - Update service instance
    member this.UpdateServiceInstance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/instance/update", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/sshkeys - List SSH keys
    member this.ListSshKeys(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/sshkeys", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/sshkeys - Add SSH key
    member this.AddSshKey(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/sshkeys", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/sshkeys/{key_id} - Get SSH key details
    member this.GetSshKey(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/sshkeys/{key_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/sshkeys/{key_id}/delete - Delete SSH key
    member this.DeleteSshKey(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/sshkeys/{key_id}/delete", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/sshkeys/{key_id}/setdefault - Set default SSH key
    member this.SetDefaultSshKey(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/sshkeys/{key_id}/setdefault", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/volumes - List volumes
    member this.ListVolumes(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/volumes", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/volumes - Create a storage volume
    member this.CreateVolume(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/volumes", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/volumes/types - List volume types
    member this.ListVolumeTypes(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/volumes/types", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/volumes/{volume_id} - Get volume details
    member this.GetVolume(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/volumes/{volume_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/volumes/{volume_id}/delete - Delete volume
    member this.DeleteVolume(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/volumes/{volume_id}/delete", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/templates/featured - List featured templates
    member this.ListFeaturedTemplates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/templates/featured", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/templates/{template_id} - Get template details
    member this.GetTemplate(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/templates/{template_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/templates/{template_id}/update - Update template
    member this.UpdateTemplate(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/templates/{template_id}/update", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/templates/{template_id}/delete - Delete template
    member this.DeleteTemplate(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/templates/{template_id}/delete", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/clusters - List GPU clusters
    member this.ListClusters(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/clusters", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/clusters - Create a GPU cluster
    member this.CreateCluster(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/clusters", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/clusters/types - List available GPU cluster types
    member this.ListClusterTypes(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/clusters/types", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/cluster - Get service cluster
    member this.GetServiceCluster(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/cluster", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/clusters/{cluster_id} - Get cluster details
    member this.GetCluster(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/clusters/{cluster_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/clusters/{cluster_id}/delete - Delete cluster
    member this.DeleteCluster(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/clusters/{cluster_id}/delete", defaultArg parameters Map.empty)
        }

