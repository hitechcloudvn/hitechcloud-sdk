(ns hitechcloud.sdk.cloud_service
  (:require [hitechcloud.sdk.http-client :as http]))

;; Cloud Service: VM shutdown, reset, hostname, IP pools, networks, interfaces

(defn shutdown_vm "POST /api/service/{id}/vms/{vmid}/shutdown - Perform graceful shutdown" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/shutdown" params))

(defn reset_vm "POST /api/service/{id}/vms/{vmid}/reset - Reset virtual server power" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/reset" params))

(defn change_hostname "POST /api/service/{id}/vms/{vmid}/hostname - Update VM hostname" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/hostname (use the Bare Metal update-hostname call (service/{id}/hostname))"))

(defn list_ip_pools "GET /api/service/{id}/vms/{vmid}/ippool - List IP pools" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}/ippool" params))

(defn allocate_ip "POST /api/service/{id}/vms/{vmid}/ippool/{pool} - Allocate new IP" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/ippool/{pool}" params))

(defn list_networks "GET /api/service/{id}/networks - List available networks" [client & [params]] (http/http-get client "/api/service/{id}/networks" params))

(defn add_interface "POST /api/service/{id}/vms/{vmid}/interfaces - Add network interface" [client & [params]] (http/http-post client "/api/service/{id}/vms/{vmid}/interfaces" params))

(defn get_interface "GET /api/service/{id}/vms/{vmid}/interfaces/{iface} - Get interface details" [client & [params]] (http/http-get client "/api/service/{id}/vms/{vmid}/interfaces/{iface}" params))

(defn update_interface "PUT /api/service/{id}/vms/{vmid}/interfaces/{iface} - Update interface" [client & [params]] (http/http-put client "/api/service/{id}/vms/{vmid}/interfaces/{iface}" params))

(defn remove_interface "DELETE /api/service/{id}/vms/{vmid}/interfaces/{iface} - Remove interface" [client & [params]] (http/http-delete client "/api/service/{id}/vms/{vmid}/interfaces/{iface}" params))

