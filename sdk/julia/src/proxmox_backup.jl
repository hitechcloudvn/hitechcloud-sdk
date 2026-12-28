# Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token
struct ProxmoxBackupResource
    http::HttpClient
end

# GET /api/service/{id}/pbs - Get backup connection info
function get_connection_info(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)")
end

# GET /api/service/{id}/pbs/credentials - Get backup credentials
function get_credentials(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)")
end

# GET /api/service/{id}/pbs/usage - Get backup usage
function get_usage(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)")
end

# GET /api/service/{id}/pbs/metrics - Get backup metrics
function get_metrics(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)")
end

# GET /api/service/{id}/pbs/snapshots - List snapshots
function list_snapshots(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)")
end

# GET /api/service/{id}/pbs/groups - List backup groups
function list_groups(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)")
end

# POST /api/service/{id}/pbs/password - Change backup password
function change_password(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)")
end

# POST /api/service/{id}/pbs/token - Rotate API token
function rotate_token(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)")
end

# DELETE /api/service/{id}/pbs/token - Revoke API token
function revoke_token(r::ProxmoxBackupResource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)")
end
