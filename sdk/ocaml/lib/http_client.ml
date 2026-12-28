(** HTTP client for the HiTechCloud User API (v1 OCaml SDK).

    Every call takes [params : (string * Yojson.Safe.t) list]. Path placeholders such as
    [{id}] are filled from it (e.g. [[("id", `Int 123)]]); the remaining entries are the
    query string (GET/DELETE) or the JSON body (POST/PUT). *)

let sdk_version = "2.3.0"

(** v1 paths already start with /api *)
let base_url_production = "https://api.hitechcloud.vn"
let base_url_ote = "https://ote.hitechcloud.vn"

exception Endpoint_not_available of string

type client = {
  base_url : string;
  token : string option;
  timeout : int;
  max_retries : int;
}

let create ?(base_url = base_url_production) ?token ?(timeout = 30) ?(max_retries = 3) () =
  { base_url; token; timeout; max_retries }

(** Fails (without a request) for endpoints that are not part of the HiTechCloud User API. *)
let unavailable message = Lwt.fail (Endpoint_not_available message)

let headers client =
  let h = Cohttp.Header.of_list [
    ("Content-Type", "application/json");
    ("Accept", "application/json");
    ("User-Agent", "hitechcloud-sdk-ocaml/" ^ sdk_version);
  ] in
  match client.token with Some t -> Cohttp.Header.add h "Authorization" ("Bearer " ^ t) | None -> h

let scalar = function
  | `String s -> s
  | `Int i -> string_of_int i
  | `Intlit s -> s
  | `Float f -> Printf.sprintf "%g" f
  | `Bool b -> string_of_bool b
  | j -> Yojson.Safe.to_string j

let power_action v =
  match String.lowercase_ascii v with
  | "poweron" | "on" | "start" -> "poweron"
  | "poweroff" | "off" | "stop" | "shutdown" -> "poweroff"
  | "reboot" | "restart" | "reset" -> "reboot"
  | _ -> invalid_arg (Printf.sprintf "unsupported power action '%s' (use poweron, poweroff or reboot)" v)

(** Fills {name} placeholders; returns the path and the unused params. *)
let fill_path path params =
  let re = Str.regexp "{\\([A-Za-z_][A-Za-z0-9_]*\\)}" in
  let rec loop path rest =
    match Str.search_forward re path 0 with
    | exception Not_found -> (path, rest)
    | _ ->
      let key = Str.matched_group 1 path in
      let value =
        match List.assoc_opt key rest with
        | Some v when scalar v <> "" -> scalar v
        | _ -> invalid_arg (Printf.sprintf "missing path parameter '%s' for %s" key path)
      in
      let value = if key = "action" then power_action value else value in
      let path = Str.global_replace (Str.regexp_string ("{" ^ key ^ "}")) (Uri.pct_encode ~component:`Path value) path in
      loop path (List.remove_assoc key rest)
  in
  loop path params

let request client meth path params =
  match fill_path path params with
  | exception Invalid_argument m -> Lwt.fail (Invalid_argument m)
  | (p, rest) ->
    let uri = Uri.of_string (client.base_url ^ p) in
    let headers = headers client in
    let open Lwt.Infix in
    let call =
      match meth with
      | `GET | `DELETE ->
        let uri = Uri.add_query_params' uri (List.map (fun (k, v) -> (k, scalar v)) rest) in
        Cohttp_lwt_unix.Client.call ~headers meth uri
      | _ ->
        let body = Cohttp_lwt.Body.of_string (Yojson.Safe.to_string (`Assoc rest)) in
        Cohttp_lwt_unix.Client.call ~headers ~body meth uri
    in
    call >>= fun (_resp, body) ->
    Cohttp_lwt.Body.to_string body >|= fun s ->
    Yojson.Safe.from_string s

let get client path params = request client `GET path params
let post client path params = request client `POST path params
let put client path params = request client `PUT path params
let delete client path params = request client `DELETE path params
