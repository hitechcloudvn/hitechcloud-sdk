namespace HiTechCloud.SDK

/// URL Shortener: shorten URLs, manage links, stats
type UrlShortenerResource(httpClient: HttpClient) =

    /// POST /api/url-shortener/shorten - Shorten a URL
    member this.Shorten(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("POST", "/api/url-shortener/shorten", defaultArg parameters Map.empty)
        }

    /// GET /api/url-shortener/links - List links
    member this.ListLinks(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/url-shortener/links", defaultArg parameters Map.empty)
        }

    /// GET /api/url-shortener/config - Get shortener config
    member this.GetConfig(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/url-shortener/config", defaultArg parameters Map.empty)
        }

    /// GET /api/url-shortener/stats - Get link stats
    member this.GetStats(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/url-shortener/stats", defaultArg parameters Map.empty)
        }

    /// GET /api/url-shortener/links/{id} - Get link details
    member this.GetLink(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/url-shortener/links/{id}", defaultArg parameters Map.empty)
        }

    /// DELETE /api/url-shortener/links/{id} - Delete link
    member this.DeleteLink(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("DELETE", "/api/url-shortener/links/{id}", defaultArg parameters Map.empty)
        }

