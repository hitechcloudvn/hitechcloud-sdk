#' Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token
#' @param http HttpClient object
#' @return Resource object
#' @export
ProxmoxBackupResource <- function(http) {
  env <- new.env(parent = emptyenv())
  env$http <- http
  class(env) <- "ProxmoxBackupResource"
  env
}

#' GET /api/service/{id}/pbs - Get backup connection info
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getConnectionInfo <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)")
}

#' GET /api/service/{id}/pbs/credentials - Get backup credentials
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getCredentials <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)")
}

#' GET /api/service/{id}/pbs/usage - Get backup usage
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getUsage <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)")
}

#' GET /api/service/{id}/pbs/metrics - Get backup metrics
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getMetrics <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)")
}

#' GET /api/service/{id}/pbs/snapshots - List snapshots
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
listSnapshots <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)")
}

#' GET /api/service/{id}/pbs/groups - List backup groups
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
listGroups <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)")
}

#' POST /api/service/{id}/pbs/password - Change backup password
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
changePassword <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)")
}

#' POST /api/service/{id}/pbs/token - Rotate API token
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
rotateToken <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)")
}

#' DELETE /api/service/{id}/pbs/token - Revoke API token
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
revokeToken <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)")
}

