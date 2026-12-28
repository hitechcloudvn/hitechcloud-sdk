namespace HiTechCloud.SDK

/// WillExpired: expiring services and domains management
type WillExpiredResource(httpClient: HttpClient) =

    /// GET /api/willexpired - List expiring services and domains
    member this.ListExpiring(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired", defaultArg parameters Map.empty)
        }

    /// GET /api/willexpired/summary - Expiring summary
    member this.GetSummary(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired/summary", defaultArg parameters Map.empty)
        }

    /// GET /api/willexpired/config - Module configuration
    member this.GetConfig(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired/config", defaultArg parameters Map.empty)
        }

    /// GET /api/willexpired/invoices - Open renewal invoices
    member this.ListOpenInvoices(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired/invoices", defaultArg parameters Map.empty)
        }

    /// GET /api/willexpired/requests - Renewal request log
    member this.ListRequests(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired/requests", defaultArg parameters Map.empty)
        }

    /// GET /api/willexpired/export - Export all expiring items
    member this.ExportAll(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired/export", defaultArg parameters Map.empty)
        }

    /// GET /api/willexpired/{type}/{id} - Get item detail
    member this.GetItem(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired/{type}/{id}", defaultArg parameters Map.empty)
        }

    /// POST /api/willexpired/{type}/{id}/renew - Renew item
    member this.Renew(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/willexpired/{type}/{id}/renew", defaultArg parameters Map.empty)
        }

    /// GET /api/willexpired/{type}/{id}/autorenew - Get auto-renew status
    member this.GetAutorenew(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/willexpired/{type}/{id}/autorenew", defaultArg parameters Map.empty)
        }

    /// PUT /api/willexpired/{type}/{id}/autorenew - Set auto-renew
    member this.SetAutorenew(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/willexpired/{type}/{id}/autorenew", defaultArg parameters Map.empty)
        }

