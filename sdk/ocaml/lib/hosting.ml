(** Hosting Services: reinstall, status, bandwidth, reset *)

(** GET /api/service/{id}/reinstall - Return installation options *)
let get_reinstall_details client params =
  Http_client.get client "/api/service/{id}/reinstall" params

(** POST /api/service/{id}/reinstall - Reinstall server *)
let reinstall client params =
  Http_client.post client "/api/service/{id}/reinstall" params

(** GET /api/service/{id}/status - Return server power status *)
let get_status client params =
  Http_client.get client "/api/service/{id}/status" params

(** GET /api/service/{id}/bandwidth - Return bandwidth usage graphs *)
let get_bandwidth_graphs client params =
  Http_client.get client "/api/service/{id}/bandwidth" params

(** GET /api/service/{id}/bandwidth - Return bandwidth usage and billing *)
let get_bandwidth_usage client params =
  Http_client.get client "/api/service/{id}/bandwidth" params

(** POST /api/service/{id}/reset - Reset server *)
let reset client params =
  Http_client.post client "/api/service/{id}/reset" params

