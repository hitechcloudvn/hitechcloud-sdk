namespace HiTechCloud.SDK

/// Billing & Contracts: balance, invoices, payment methods
type BillingResource(httpClient: HttpClient) =

    /// GET /api/balance - Get account balance and credit
    member this.GetBalance(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/balance", defaultArg parameters Map.empty)
        }

    /// GET /api/invoice - List all invoices
    member this.ListInvoices(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/invoice", defaultArg parameters Map.empty)
        }

    /// GET /api/invoice/{id} - Get invoice details
    member this.GetInvoice(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/invoice/{id}", defaultArg parameters Map.empty)
        }

    /// POST /api/invoice/{id}/credit - Apply account credit to invoice
    member this.ApplyCredit(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/invoice/{id}/credit", defaultArg parameters Map.empty)
        }

    /// GET /api/payment - List available payment methods
    member this.GetPaymentMethods(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/payment", defaultArg parameters Map.empty)
        }

    /// GET /api/payment/fees - List payment methods with fees
    member this.GetPaymentFees(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/payment/fees", defaultArg parameters Map.empty)
        }

