(** Service Status: list and manage service statuses *)

(** GET /api/statuses - Returns a list of all statuses *)
let list client params =
  Http_client.get client "/api/statuses" params

(** PUT /api/statuses/{id} - Returns details of status *)
let get client params =
  Http_client.put client "/api/statuses/{id}" params

