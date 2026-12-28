(** Cloud Instance: full VM lifecycle management *)

(** GET /api/service/{id}/vms - List virtual servers *)
let list_vms client params =
  Http_client.get client "/api/service/{id}/vms" params

(** POST /api/service/{id}/vms - Create new virtual server *)
let create_vm client params =
  Http_client.post client "/api/service/{id}/vms" params

(** GET /api/service/{id}/vms/{vmid} - Get VM details *)
let get_vm client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}" params

(** DELETE /api/service/{id}/vms/{vmid} - Remove virtual server *)
let destroy_vm client params =
  Http_client.delete client "/api/service/{id}/vms/{vmid}" params

(** PUT /api/service/{id}/vms/{vmid} - Edit/resize virtual server *)
let resize_vm client params =
  Http_client.put client "/api/service/{id}/vms/{vmid}" params

(** POST /api/service/{id}/vms/{vmid}/stop - Stop virtual server *)
let stop_vm client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/stop" params

(** POST /api/service/{id}/vms/{vmid}/start - Start virtual server *)
let start_vm client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/start" params

(** POST /api/service/{id}/vms/{vmid}/reboot - Reboot virtual server *)
let reboot_vm client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/reboot" params

(** POST /api/service/{id}/vms/{vmid}/resetpwd - Reset root password *)
let reset_password client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/resetpwd" params

(** POST /api/service/{id}/vms/{vmid}/rebuild - Rebuild server *)
let rebuild_vm client params =
  Http_client.post client "/api/service/{id}/vms/{vmid}/rebuild" params

(** GET /api/service/{id}/vms/{vmid}/ips - List IPs assigned to VM *)
let list_vm_ips client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}/ips" params

(** POST /api/service/{id}/vms/{vmid}/ips - Assign IP to VM *)
let assign_ip _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/ips (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)"

(** GET /api/service/{id}/vms/{vmid}/interfaces - List network interfaces *)
let list_interfaces client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}/interfaces" params

(** GET /api/service/{id}/vms/{vmid}/usage/cpu - CPU usage graph *)
let get_cpu_usage client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}/usage/cpu" params

(** GET /api/service/{id}/vms/{vmid}/usage/net - Network usage graph *)
let get_network_usage client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}/usage/net" params

(** GET /api/service/{id}/vms/{vmid}/usage/disk - Disk usage graph *)
let get_disk_usage _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/usage/disk (use the client area)"

(** GET /api/service/{id}/vms/{vmid}/storage - List disks attached to VM *)
let list_disks _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/storage (use the client area)"

(** PUT /api/service/{id}/vms/{vmid}/storage/{diskid} - Resize disk *)
let resize_disk _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: PUT service/{id}/vms/{vmid}/storage/{diskid} (use the client area)"

(** GET /api/service/{id}/images - List ISO images *)
let list_iso_images _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/images (use the client area)"

(** POST /api/service/{id}/images - Add ISO image *)
let add_iso_image _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST service/{id}/images (use the client area)"

(** GET /api/service/{id}/vms/{vmid}/ips (iface as query) - List available IPs *)
let list_available_ips client params =
  Http_client.get client "/api/service/{id}/vms/{vmid}/ips" params

(** DELETE /api/service/{id}/vms/{vmid}/ips/{ipid} - Remove IP from VM *)
let remove_ip _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: DELETE service/{id}/vms/{vmid}/ips/{ipid} (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)"

(** GET /api/service/{id}/vms/{vmid}/rdns - Get reverse DNS entries *)
let get_rdns _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))"

(** POST /api/service/{id}/vms/{vmid}/rdns - Update reverse DNS entries *)
let update_rdns _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))"

(** POST /api/service/{id}/vms/{vmid}/rebuild_network - Rebuild network *)
let rebuild_network _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rebuild_network (use the client area)"

