namespace HiTechCloud.SDK

/// Cart: shopping cart management
type CartResource(httpClient: HttpClient) =

    /// GET /api/category - Return a list of product categories
    member this.ListCategories(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/category", defaultArg parameters Map.empty)
        }

    /// GET /api/category/{category_id}/product - List products in category
    member this.ListProducts(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/category/{category_id}/product", defaultArg parameters Map.empty)
        }

    /// GET /api/order/{product_id} - Get product configuration details
    member this.GetProductConfig(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/order/{product_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/order/{product_id} - Order new service
    member this.OrderProduct(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/order/{product_id}", defaultArg parameters Map.empty)
        }

    /// POST /api/order - Order multiple services
    member this.OrderMultiple(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/order", defaultArg parameters Map.empty)
        }

    /// POST /api/quote - Calculate order cost and recurring prices
    member this.GetQuote(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/quote", defaultArg parameters Map.empty)
        }

