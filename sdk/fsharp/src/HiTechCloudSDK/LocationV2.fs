namespace HiTechCloud.SDK

/// LocationV2: countries, states, cities lookup
type LocationV2Resource(httpClient: HttpClient) =

    /// GET /api/location_v2/countries - Return list of countries
    member this.ListCountries(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/location_v2/countries", defaultArg parameters Map.empty)
        }

    /// GET /api/location_v2/{code}/state - Return states for a country code
    member this.GetStates(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/location_v2/{code}/state", defaultArg parameters Map.empty)
        }

    /// GET /api/location_v2/state/{id}/city - Return cities for a state ID
    member this.GetCities(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/location_v2/state/{id}/city", defaultArg parameters Map.empty)
        }

    /// GET /api/location_v2/state/city/{name} - Return cities for a state name
    member this.GetCitiesByStateName(?parameters: Map<string, string>) =
        async {
            return! httpClient.RequestAsync("GET", "/api/location_v2/state/city/{name}", defaultArg parameters Map.empty)
        }

