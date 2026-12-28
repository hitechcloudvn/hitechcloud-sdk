namespace HiTechCloud.SDK

/// Notifications: manage notification preferences
type NotificationsResource(httpClient: HttpClient) =

    /// GET /api/notifications - List all notifications
    member this.List(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/notifications", defaultArg parameters Map.empty)
        }

    /// GET /api/notifications/new - Return only new portal notifications
    member this.ListNew(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/notifications/new", defaultArg parameters Map.empty)
        }

    /// PUT /api/notifications/{id}/ack - Mark notification as read
    member this.Acknowledge(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("PUT", "/api/notifications/{id}/ack", defaultArg parameters Map.empty)
        }

