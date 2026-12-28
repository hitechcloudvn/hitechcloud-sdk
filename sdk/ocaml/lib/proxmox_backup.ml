(** Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token *)

(** GET /api/service/{id}/pbs - Get backup connection info *)
let get_connection_info _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)"

(** GET /api/service/{id}/pbs/credentials - Get backup credentials *)
let get_credentials _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)"

(** GET /api/service/{id}/pbs/usage - Get backup usage *)
let get_usage _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)"

(** GET /api/service/{id}/pbs/metrics - Get backup metrics *)
let get_metrics _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)"

(** GET /api/service/{id}/pbs/snapshots - List snapshots *)
let list_snapshots _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)"

(** GET /api/service/{id}/pbs/groups - List backup groups *)
let list_groups _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)"

(** POST /api/service/{id}/pbs/password - Change backup password *)
let change_password _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)"

(** POST /api/service/{id}/pbs/token - Rotate API token *)
let rotate_token _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)"

(** DELETE /api/service/{id}/pbs/token - Revoke API token *)
let revoke_token _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)"

