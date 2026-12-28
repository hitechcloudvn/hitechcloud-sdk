(** Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces *)

(** POST /api/service/{id}/vms/{vmid}/shutdown - Perform graceful shutdown *)
let shutdown_vm client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/shutdown" params

(** POST /api/service/{id}/vms/{vmid}/reset - Reset virtual server power *)
let reset_vm client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/reset" params

(** POST /api/service/{id}/vms/{vmid}/hostname - Update VM hostname *)
let change_hostname _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/hostname (use the Bare Metal update-hostname call (service/{id}/hostname))"

(** GET /api/service/{id}/vms/{vmid}/ippool - List IP pools *)
let list_ip_pools client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}/ippool" params

(** POST /api/service/{id}/vms/{vmid}/ippool/{pool} - Allocate new IP *)
let allocate_ip client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/ippool/{pool}" params

(** GET /api/service/{id}/networks - List available networks *)
let list_networks client params =
  Http_client.get client "/api/service/{id}/networks" params

(** POST /api/service/{id}/vms/{vmid}/interfaces - Add network interface *)
let add_interface client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/interfaces" params

(** GET /api/service/{id}/vms/{vmid}/interfaces/{iface} - Get interface details *)
let get_interface client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}/interfaces/{iface}" params

(** PUT /api/service/{id}/vms/{vmid}/interfaces/{iface} - Update interface *)
let update_interface client params =
  Http_client.put client "/api/service/{id}/vms/{vmid}/interfaces/{iface}" params

(** DELETE /api/service/{id}/vms/{vmid}/interfaces/{iface} - Remove interface *)
let remove_interface client params =
  Http_client.delete client "/api/service/{id}/vms/{vmid}/interfaces/{iface}" params

