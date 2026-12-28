(ns hitechcloud.sdk.proxmox_backup
  (:require [hitechcloud.sdk.http-client :as http]))

;; Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token

(defn get_connection_info "GET /api/service/{id}/pbs - Get backup connection info" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)"))

(defn get_credentials "GET /api/service/{id}/pbs/credentials - Get backup credentials" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)"))

(defn get_usage "GET /api/service/{id}/pbs/usage - Get backup usage" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)"))

(defn get_metrics "GET /api/service/{id}/pbs/metrics - Get backup metrics" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)"))

(defn list_snapshots "GET /api/service/{id}/pbs/snapshots - List snapshots" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)"))

(defn list_groups "GET /api/service/{id}/pbs/groups - List backup groups" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)"))

(defn change_password "POST /api/service/{id}/pbs/password - Change backup password" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)"))

(defn rotate_token "POST /api/service/{id}/pbs/token - Rotate API token" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)"))

(defn revoke_token "DELETE /api/service/{id}/pbs/token - Revoke API token" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)"))

