namespace HiTechCloud.SDK

/// Partner: partner program, tiers, pricing, customers, earnings, wallet, payouts, leads, referral, rates
type PartnerResource(httpClient: HttpClient) =

    /// GET /api/partner - Get partner info
    member this.GetPartnerInfo(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner", defaultArg parameters Map.empty)
        }

    /// POST /api/partner/apply - Apply to partner program
    member this.Apply(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/partner/apply", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/tiers - List partner tiers
    member this.ListTiers(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/tiers", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/pricing - Get partner pricing
    member this.GetPricing(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/pricing", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/customers - List customers
    member this.ListCustomers(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/customers", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/earnings - Get earnings
    member this.GetEarnings(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/earnings", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/wallet - Get wallet balance
    member this.GetWallet(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/wallet", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/payouts - List payouts
    member this.ListPayouts(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/payouts", defaultArg parameters Map.empty)
        }

    /// POST /api/partner/payouts - Request payout
    member this.RequestPayout(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/partner/payouts", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/leads - List leads
    member this.ListLeads(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/leads", defaultArg parameters Map.empty)
        }

    /// POST /api/partner/leads - Create lead
    member this.CreateLead(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/partner/leads", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/referral - Get referral info
    member this.GetReferral(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/referral", defaultArg parameters Map.empty)
        }

    /// GET /api/partner/rates - Get exchange rates
    member this.GetRates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/partner/rates", defaultArg parameters Map.empty)
        }

