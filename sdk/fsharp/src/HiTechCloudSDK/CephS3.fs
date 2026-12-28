namespace HiTechCloud.SDK

/// Ceph S3: S3 connection, credentials, usage, buckets, sub-users, key rotation
type CephS3Resource(httpClient: HttpClient) =

    /// GET /api/service/{id}/s3 - Get S3 connection info
    member this.GetConnectionInfo(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/s3", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/s3/credentials - Get S3 credentials with secret key
    member this.GetCredentials(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/s3/credentials", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/s3/usage - Get S3 usage
    member this.GetUsage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/s3/usage", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/s3/metrics - Get S3 metrics
    member this.GetMetrics(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/s3/metrics", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/s3/buckets - List buckets
    member this.ListBuckets(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/s3/buckets", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/s3/buckets - Create bucket
    member this.CreateBucket(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/s3/buckets", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{id}/s3/buckets/{bucket} - Delete bucket
    member this.DeleteBucket(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/service/{id}/s3/buckets/{bucket}", defaultArg parameters Map.empty)
        }

    /// GET /api/service/{id}/s3/subusers - List sub-users
    member this.ListSubusers(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/service/{id}/s3/subusers", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/s3/subusers - Create sub-user
    member this.CreateSubuser(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/s3/subusers", defaultArg parameters Map.empty)
        }

    /// DELETE /api/service/{id}/s3/subusers/{subuser} - Delete sub-user
    member this.DeleteSubuser(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/service/{id}/s3/subusers/{subuser}", defaultArg parameters Map.empty)
        }

    /// POST /api/service/{id}/s3/key - Rotate secret key
    member this.RotateSecretKey(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/service/{id}/s3/key", defaultArg parameters Map.empty)
        }

