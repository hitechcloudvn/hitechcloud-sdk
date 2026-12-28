(ns hitechcloud.sdk.cloud_instance
  (:require [hitechcloud.sdk.http-client :as http]))

;; Cloud Instance: full VM lifecycle management

(defn list_vms "GET /api/service/{id}/vms - List virtual servers" [client & [params]] (http/http-get client "/api/service/{id}/vms" params))

(defn create_vm "POST /api/service/{id}/vms - Create new virtual server" [client & [params]] (http/http-post client "/api/service/{id}/vms" params))

(defn get_vm "GET /api/service/{id}/vms/{vmid} - Get VM details" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}" params))

(defn destroy_vm "DELETE /api/service/{id}/vms/{vmid} - Remove virtual server" [client & [params]] (http/http-delete client "/api/service/{id}/vms/{vmid}" params))

(defn resize_vm "PUT /api/service/{id}/vms/{vmid} - Edit/resize virtual server" [client & [params]] (http/http-put client "/api/service/{id}/vms/{vmid}" params))

(defn stop_vm "POST /api/service/{id}/vms/{vmid}/stop - Stop virtual server" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/stop" params))

(defn start_vm "POST /api/service/{id}/vms/{vmid}/start - Start virtual server" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/start" params))

(defn reboot_vm "POST /api/service/{id}/vms/{vmid}/reboot - Reboot virtual server" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/reboot" params))

(defn reset_password "POST /api/service/{id}/vms/{vmid}/resetpwd - Reset root password" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/resetpwd" params))

(defn rebuild_vm "POST /api/service/{id}/vms/{vmid}/rebuild - Rebuild server" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/rebuild" params))

(defn list_vm_ips "GET /api/service/{id}/vms/{vmid}/ips - List IPs assigned to VM" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}/ips" params))

(defn assign_ip "POST /api/service/{id}/vms/{vmid}/ips - Assign IP to VM" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/ips (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)"))

(defn list_interfaces "GET /api/service/{id}/vms/{vmid}/interfaces - List network interfaces" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}/interfaces" params))

(defn get_cpu_usage "GET /api/service/{id}/vms/{vmid}/usage/cpu - CPU usage graph" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}/usage/cpu" params))

(defn get_network_usage "GET /api/service/{id}/vms/{vmid}/usage/net - Network usage graph" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}/usage/net" params))

(defn get_disk_usage "GET /api/service/{id}/vms/{vmid}/usage/disk - Disk usage graph" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/usage/disk (use the client area)"))

(defn list_disks "GET /api/service/{id}/vms/{vmid}/storage - List disks attached to VM" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/storage (use the client area)"))

(defn resize_disk "PUT /api/service/{id}/vms/{vmid}/storage/{diskid} - Resize disk" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: PUT service/{id}/vms/{vmid}/storage/{diskid} (use the client area)"))

(defn list_iso_images "GET /api/service/{id}/images - List ISO images" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/images (use the client area)"))

(defn add_iso_image "POST /api/service/{id}/images - Add ISO image" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST service/{id}/images (use the client area)"))

(defn list_available_ips "GET /api/service/{id}/vms/{vmid}/ips (iface as query) - List available IPs" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}/ips" params))

(defn remove_ip "DELETE /api/service/{id}/vms/{vmid}/ips/{ipid} - Remove IP from VM" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: DELETE service/{id}/vms/{vmid}/ips/{ipid} (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)"))

(defn get_rdns "GET /api/service/{id}/vms/{vmid}/rdns - Get reverse DNS entries" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))"))

(defn update_rdns "POST /api/service/{id}/vms/{vmid}/rdns - Update reverse DNS entries" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))"))

(defn rebuild_network "POST /api/service/{id}/vms/{vmid}/rebuild_network - Rebuild network" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rebuild_network (use the client area)"))

