# Proxmox Backup: PBS connection, credentials, usage, snapshots, groups, password, token

function Get-HCProxmoxBackupGetConnectionInfo {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)"
}

function Get-HCProxmoxBackupGetCredentials {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)"
}

function Get-HCProxmoxBackupGetUsage {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)"
}

function Get-HCProxmoxBackupGetMetrics {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)"
}

function Get-HCProxmoxBackupListSnapshots {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)"
}

function Get-HCProxmoxBackupListGroups {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)"
}

function Get-HCProxmoxBackupChangePassword {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)"
}

function Get-HCProxmoxBackupRotateToken {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)"
}

function Get-HCProxmoxBackupRevokeToken {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)"
}

