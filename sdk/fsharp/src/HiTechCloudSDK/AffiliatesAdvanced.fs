namespace HiTechCloud.SDK

/// AffiliatesAdvanced: advanced affiliate management with client_id
type AffiliatesAdvancedResource(httpClient: HttpClient) =

    /// GET /api/affiliates_adv/{client_id}/info - Get affiliate account info
    member this.GetInfo(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/info", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/stats - Get affiliate stats
    member this.GetStats(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/stats", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/commission-plans - Get commission plans
    member this.GetCommissionPlans(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/commission-plans", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/vouchers - Get vouchers
    member this.GetVouchers(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/vouchers", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/commissions - Get commissions
    member this.GetCommissions(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/commissions", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/referrals - Get referred clients
    member this.GetReferrals(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/referrals", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/payouts - Get payout history
    member this.GetPayouts(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/payouts", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/campaigns - Get campaigns
    member this.GetCampaigns(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/campaigns", defaultArg parameters Map.empty)
        }

    /// GET /api/affiliates_adv/{client_id}/audit - Get activity log
    member this.GetAuditLog(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/affiliates_adv/{client_id}/audit", defaultArg parameters Map.empty)
        }

    /// POST /api/affiliates_adv/{client_id}/activate - Activate affiliate account
    member this.Activate(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/affiliates_adv/{client_id}/activate", defaultArg parameters Map.empty)
        }

    /// POST /api/affiliates_adv/{client_id}/commission-plan/{commission_id} - Set commission plan
    member this.SetCommissionPlan(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/affiliates_adv/{client_id}/commission-plan/{commission_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/affiliates_adv/{client_id}/vouchers/{plan_id} - Create voucher
    member this.CreateVoucher(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/affiliates_adv/{client_id}/vouchers/{plan_id}", defaultArg parameters Map.empty)
        }

    /// DELETE /api/affiliates_adv/{client_id}/vouchers/{voucher_id} - Delete voucher
    member this.DeleteVoucher(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/affiliates_adv/{client_id}/vouchers/{voucher_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/affiliates_adv/{client_id}/landing-page - Set landing page
    member this.SetLandingPage(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/affiliates_adv/{client_id}/landing-page", defaultArg parameters Map.empty)
        }

