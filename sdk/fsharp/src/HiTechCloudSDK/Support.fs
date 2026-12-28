namespace HiTechCloud.SDK

/// Support: tickets, departments, news, knowledgebase
type SupportResource(httpClient: HttpClient) =

    /// GET /api/tickets - List support tickets
    member this.ListTickets(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/tickets", defaultArg parameters Map.empty)
        }

    /// POST /api/tickets - Create new support ticket
    member this.CreateTicket(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/tickets", defaultArg parameters Map.empty)
        }

    /// GET /api/tickets/{number} - Get ticket details with replies
    member this.GetTicket(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/tickets/{number}", defaultArg parameters Map.empty)
        }

    /// POST /api/tickets/{number} - Reply to ticket
    member this.Reply(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/tickets/{number}", defaultArg parameters Map.empty)
        }

    /// GET /api/ticket/attachment/{file} - Get ticket attachment
    member this.GetAttachment(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/ticket/attachment/{file}", defaultArg parameters Map.empty)
        }

    /// PUT /api/tickets/{number}/open - Re-open closed ticket
    member this.Reopen(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/tickets/{number}/open", defaultArg parameters Map.empty)
        }

    /// PUT /api/tickets/{number}/close - Close ticket
    member this.Close(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/tickets/{number}/close", defaultArg parameters Map.empty)
        }

    /// GET /api/ticket/departments - List ticket departments
    member this.ListDepartments(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/ticket/departments", defaultArg parameters Map.empty)
        }

    /// GET /api/news - List news
    member this.ListNews(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/news", defaultArg parameters Map.empty)
        }

    /// GET /api/news/{news_id} - Get news item details
    member this.GetNews(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/news/{news_id}", defaultArg parameters Map.empty)
        }

    /// GET /api/knowledgebase - List knowledgebase categories
    member this.ListKnowledgebaseCategories(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/knowledgebase", defaultArg parameters Map.empty)
        }

    /// GET /api/knowledgebase/{category_id} - Get category with articles
    member this.GetKnowledgebaseCategory(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/knowledgebase/{category_id}", defaultArg parameters Map.empty)
        }

    /// GET /api/knowledgebase/article/{article_id} - Get article details
    member this.GetKnowledgebaseArticle(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/knowledgebase/article/{article_id}", defaultArg parameters Map.empty)
        }

