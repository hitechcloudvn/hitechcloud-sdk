#!/usr/bin/env bash
# Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token
SCRIPT_DIR="${BASH_SOURCE[0]%/*}"
source "${SCRIPT_DIR}/http_client.sh"

# GET /api/service/{id}/pbs - Get backup connection info
get-connection-info() {
    hc_unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)"
}

# GET /api/service/{id}/pbs/credentials - Get backup credentials
get-credentials() {
    hc_unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)"
}

# GET /api/service/{id}/pbs/usage - Get backup usage
get-usage() {
    hc_unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)"
}

# GET /api/service/{id}/pbs/metrics - Get backup metrics
get-metrics() {
    hc_unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)"
}

# GET /api/service/{id}/pbs/snapshots - List snapshots
list-snapshots() {
    hc_unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)"
}

# GET /api/service/{id}/pbs/groups - List backup groups
list-groups() {
    hc_unavailable "not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)"
}

# POST /api/service/{id}/pbs/password - Change backup password
change-password() {
    hc_unavailable "not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)"
}

# POST /api/service/{id}/pbs/token - Rotate API token
rotate-token() {
    hc_unavailable "not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)"
}

# DELETE /api/service/{id}/pbs/token - Revoke API token
revoke-token() {
    hc_unavailable "not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)"
}

