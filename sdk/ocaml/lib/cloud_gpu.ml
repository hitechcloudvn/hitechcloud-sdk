(** Cloud GPU: GPU instance management *)

(** PUT /api/service/{id}/vms/reboot - Reboot virtual server *)
let reboot client params =
  Http_client.put client "/api/service/{id}/vms/reboot" params

(** PUT /api/service/{id}/vms/stop - Stop virtual server *)
let stop client params =
  Http_client.put client "/api/service/{id}/vms/stop" params

(** PUT /api/service/{id}/vms/start - Start virtual server *)
let start client params =
  Http_client.put client "/api/service/{id}/vms/start" params

(** GET /api/service/{id}/vms/firewall - Get firewall rules *)
let get_firewall_rules client params =
  Http_client.get client "/api/service/{id}/vms/firewall" params

(** POST /api/service/{id}/vms/firewall - Add firewall rules *)
let add_firewall_rules client params =
  Http_client.post client "/api/service/{id}/vms/firewall" params

(** DELETE /api/service/{id}/vms/firewall/{position} - Remove firewall rule *)
let remove_firewall_rule client params =
  Http_client.delete client "/api/service/{id}/vms/firewall/{position}" params

