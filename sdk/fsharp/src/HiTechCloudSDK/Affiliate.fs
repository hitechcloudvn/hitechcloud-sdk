namespace HiTechCloud.SDK

/// Affiliate: affiliate program management
type AffiliateResource(httpClient: HttpClient) =

    /// GET /api/affiliates/summary - Get Affiliate summary
    member this.GetSummary(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates/summary", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates/campaigns - Get Affiliate campaigns
    member this.ListCampaigns(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates/campaigns", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates/commissions - Get Affiliate commissions
    member this.ListCommissions(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates/commissions", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates/payouts - Get Affiliate payouts
    member this.ListPayouts(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates/payouts", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates/vouchers - Get Affiliate vouchers
    member this.ListVouchers(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates/vouchers", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates/commissionplans - Get Affiliate commission plans
    member this.ListCommissionPlans(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates/commissionplans", defaultArg parameters Map.empty)
        }

