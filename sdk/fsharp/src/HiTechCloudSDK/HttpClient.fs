namespace HiTechCloud.SDK

open System
open System.Net.Http
open System.Text
open System.Text.Json
open System.Text.RegularExpressions

/// Raised by methods whose endpoint is not part of the HiTechCloud User API.
exception EndpointNotAvailableException of string

/// SDK version and base URLs (v1 paths already start with /api).
module Defaults =
    [<Literal>]
    let SdkVersion = "2.3.0"
    [<Literal>]
    let BaseUrlProduction = "https://api.hitechcloud.vn"
    [<Literal>]
    let BaseUrlOte = "https://ote.hitechcloud.vn"

/// Paths contain {name} placeholders filled from the parameters map of each call,
/// e.g. client.Services.GetServiceDetails(Map [ "id", "123" ]). The remaining entries are
/// the query string (GET/DELETE) or the JSON body (POST/PUT).
type HttpClient(baseUrl: string, token: string option, timeout: int, maxRetries: int) =
    let client = new System.Net.Http.HttpClient(BaseAddress = Uri(baseUrl))
    do client.Timeout <- TimeSpan.FromSeconds(float timeout)
    let placeholder = Regex(@"\{([A-Za-z_][A-Za-z0-9_]*)\}")
    let powerActions =
        Map [ "poweron", "poweron"; "on", "poweron"; "start", "poweron"
              "poweroff", "poweroff"; "off", "poweroff"; "stop", "poweroff"; "shutdown", "poweroff"
              "reboot", "reboot"; "restart", "reboot"; "reset", "reboot" ]

    member _.MaxRetries = maxRetries

    /// Fills {name} placeholders; returns the path and the unused parameters.
    member _.FillPath(path: string, parameters: Map<string, string>) =
        let mutable p = path
        let mutable rest = parameters
        for m in placeholder.Matches(path) do
            let key = m.Groups.[1].Value
            match rest.TryFind key with
            | Some v when v <> "" ->
                let v =
                    if key = "action" then
                        match powerActions.TryFind(v.ToLowerInvariant()) with
                        | Some a -> a
                        | None -> invalidArg "action" (sprintf "unsupported power action '%s' (use poweron, poweroff or reboot)" v)
                    else v
                p <- p.Replace("{" + key + "}", Uri.EscapeDataString v)
                rest <- rest.Remove key
            | _ -> invalidArg key (sprintf "missing path parameter '%s' for %s" key path)
        p, rest

    member this.RequestAsync(httpMethod: string, path: string, parameters: Map<string, string>) =
        async {
            let p, rest = this.FillPath(path, parameters)
            let url =
                if (httpMethod = "GET" || httpMethod = "DELETE") && not rest.IsEmpty then
                    let qs = rest |> Map.toSeq |> Seq.map (fun (k, v) -> sprintf "%s=%s" (Uri.EscapeDataString k) (Uri.EscapeDataString v)) |> String.concat "&"
                    sprintf "%s?%s" p qs
                else p
            use msg = new HttpRequestMessage(HttpMethod(httpMethod), url)
            msg.Headers.Add("Accept", "application/json")
            msg.Headers.Add("User-Agent", "hitechcloud-sdk-fsharp/" + Defaults.SdkVersion)
            token |> Option.iter (fun t -> msg.Headers.Add("Authorization", sprintf "Bearer %s" t))
            if httpMethod = "POST" || httpMethod = "PUT" then
                msg.Content <- new StringContent(JsonSerializer.Serialize(rest), Encoding.UTF8, "application/json")
            let! resp = client.SendAsync(msg) |> Async.AwaitTask
            let! body = resp.Content.ReadAsStringAsync() |> Async.AwaitTask
            return JsonDocument.Parse(body).RootElement
        }

    interface IDisposable with
        member _.Dispose() = client.Dispose()
