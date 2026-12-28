namespace HiTechCloud.SDK

/// Contacts: manage account contacts
type ContactsResource(httpClient: HttpClient) =

    /// GET /api/contact - Return a list of contacts on this account
    member this.List(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/contact", defaultArg parameters Map.empty)
        }

    /// POST /api/contact - Create new contact account
    member this.Create(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/contact", defaultArg parameters Map.empty)
        }

    /// GET /api/contact/privileges - List possible contact privileges
    member this.GetPrivileges(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/contact/privileges", defaultArg parameters Map.empty)
        }

    /// GET /api/contact/{id} - Get contact details
    member this.Get(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/contact/{id}", defaultArg parameters Map.empty)
        }

    /// PUT /api/contact/{id} - Update contact details
    member this.Update(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/contact/{id}", defaultArg parameters Map.empty)
        }

