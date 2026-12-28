namespace HiTechCloud.SDK

/// Domains: WHOIS, nameservers, EPP, registration, contact, email forwarding
type DomainsResource(httpClient: HttpClient) =

    /// GET /api/domain - List domains under your account
    member this.List(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id} - Get domain details
    member this.Get(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/name/{name} - Get domain details by name
    member this.GetByName(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/name/{name}", defaultArg parameters Map.empty)
        }

    /// GET /api/whois/{domain} - WHOIS lookup
    member this.Whois(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/whois/{domain}", defaultArg parameters Map.empty)
        }

    /// GET /api/whoislookup/{domain} - Perform WHOIS lookup
    member this.WhoisLookup(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/whoislookup/{domain}", defaultArg parameters Map.empty)
        }

    /// POST /api/domain/lookup (pass name) - Check domain availability
    member this.CheckAvailability(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/domain/lookup", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/ns - Get domain nameservers
    member this.GetNameservers(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/ns", defaultArg parameters Map.empty)
        }

    /// PUT /api/domain/{id}/ns - Update domain nameservers
    member this.UpdateNameservers(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/domain/{id}/ns", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/epp - Get domain EPP code
    member this.GetEppCode(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/epp", defaultArg parameters Map.empty)
        }

    /// POST /api/domain/{id}/sync - Synchronize domain
    member this.Sync(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/domain/{id}/sync", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/reglock - Get domain lock status
    member this.GetLock(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/reglock", defaultArg parameters Map.empty)
        }

    /// PUT /api/domain/{id}/reglock - Update domain lock
    member this.UpdateLock(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/domain/{id}/reglock", defaultArg parameters Map.empty)
        }

    /// PUT /api/domain/{id}/idprotection - Update ID protection
    member this.UpdateIdProtection(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/domain/{id}/idprotection", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/contact - Get domain contact info
    member this.GetContact(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/contact", defaultArg parameters Map.empty)
        }

    /// PUT /api/domain/{id}/contact - Update domain contact info
    member this.UpdateContact(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/domain/{id}/contact", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/emforwarding - Get email forwarding
    member this.GetEmailForwarding(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/emforwarding", defaultArg parameters Map.empty)
        }

    /// PUT /api/domain/{id}/emforwarding - Update email forwarding
    member this.UpdateEmailForwarding(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/domain/{id}/emforwarding", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/order - List available TLDs
    member this.GetAvailableTlds(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/order", defaultArg parameters Map.empty)
        }

    /// POST /api/domain/order - Order new domain
    member this.Order(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/domain/order", defaultArg parameters Map.empty)
        }

    /// POST /api/domain/{id}/renew - Renew domain
    member this.Renew(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/domain/{id}/renew", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/order/{id}/form - Get additional data for TLD
    member this.GetTldForm(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/order/{id}/form", defaultArg parameters Map.empty)
        }

    /// GET /api/domain/{id}/documents - Get domain documents
    member this.GetDocuments(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/domain/{id}/documents", defaultArg parameters Map.empty)
        }

