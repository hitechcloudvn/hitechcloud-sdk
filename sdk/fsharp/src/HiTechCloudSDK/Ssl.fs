namespace HiTechCloud.SDK

/// SSL Certificates: list, order, download certificates
type SSLResource(httpClient: HttpClient) =

    /// GET /api/certificate - List all SSL certificates
    member this.List(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/certificate", defaultArg parameters Map.empty)
        }

    /// GET /api/certificate/{id} - Return certificate details
    member this.Get(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/certificate/{id}", defaultArg parameters Map.empty)
        }

    /// GET /api/certificate/{id}/crt - Download X.509 certificate
    member this.Download(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/certificate/{id}/crt", defaultArg parameters Map.empty)
        }

    /// GET /api/certificate/order - List available certificates for purchase
    member this.ListAvailable(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/certificate/order", defaultArg parameters Map.empty)
        }

    /// POST /api/certificate/order - Order new certificate
    member this.Order(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/certificate/order", defaultArg parameters Map.empty)
        }

    /// GET /api/certificate/order/{product_id}/software - List server software
    member this.ListServerSoftware(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/certificate/order/{product_id}/software", defaultArg parameters Map.empty)
        }

