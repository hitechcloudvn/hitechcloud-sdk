# Cloud Instance: full VM lifecycle management

function Get-HCCloudInstanceListVms {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "GET" -Path "/api/service/{id}/vms" -Params $Params
}

function Get-HCCloudInstanceCreateVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "POST" -Path "/api/service/{id}/vms" -Params $Params
}

function Get-HCCloudInstanceGetVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "GET" -Path "/api/service/{id}/vms/{vmid}" -Params $Params
}

function Get-HCCloudInstanceDestroyVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "DELETE" -Path "/api/service/{id}/vms/{vmid}" -Params $Params
}

function Get-HCCloudInstanceResizeVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "PUT" -Path "/api/service/{id}/vms/{vmid}" -Params $Params
}

function Get-HCCloudInstanceStopVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "POST" -Path "/api/service/{id}/vms/{vmid}/stop" -Params $Params
}

function Get-HCCloudInstanceStartVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "POST" -Path "/api/service/{id}/vms/{vmid}/start" -Params $Params
}

function Get-HCCloudInstanceRebootVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "POST" -Path "/api/service/{id}/vms/{vmid}/reboot" -Params $Params
}

function Get-HCCloudInstanceResetPassword {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "POST" -Path "/api/service/{id}/vms/{vmid}/resetpwd" -Params $Params
}

function Get-HCCloudInstanceRebuildVm {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "POST" -Path "/api/service/{id}/vms/{vmid}/rebuild" -Params $Params
}

function Get-HCCloudInstanceListVmIps {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "GET" -Path "/api/service/{id}/vms/{vmid}/ips" -Params $Params
}

function Get-HCCloudInstanceAssignIp {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/ips (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)"
}

function Get-HCCloudInstanceListInterfaces {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "GET" -Path "/api/service/{id}/vms/{vmid}/interfaces" -Params $Params
}

function Get-HCCloudInstanceGetCpuUsage {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "GET" -Path "/api/service/{id}/vms/{vmid}/usage/cpu" -Params $Params
}

function Get-HCCloudInstanceGetNetworkUsage {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "GET" -Path "/api/service/{id}/vms/{vmid}/usage/net" -Params $Params
}

function Get-HCCloudInstanceGetDiskUsage {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/usage/disk (use the client area)"
}

function Get-HCCloudInstanceListDisks {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/storage (use the client area)"
}

function Get-HCCloudInstanceResizeDisk {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: PUT service/{id}/vms/{vmid}/storage/{diskid} (use the client area)"
}

function Get-HCCloudInstanceListIsoImages {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/images (use the client area)"
}

function Get-HCCloudInstanceAddIsoImage {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST service/{id}/images (use the client area)"
}

function Get-HCCloudInstanceListAvailableIps {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    Invoke-HCRequest -Method "GET" -Path "/api/service/{id}/vms/{vmid}/ips" -Params $Params
}

function Get-HCCloudInstanceRemoveIp {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: DELETE service/{id}/vms/{vmid}/ips/{ipid} (list IPs with GET service/{id}/vms/{vmid}/ips; add or remove them in the client area)"
}

function Get-HCCloudInstanceGetRdns {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))"
}

function Get-HCCloudInstanceUpdateRdns {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rdns (use the Network Services rDNS call (service/{id}/rdns))"
}

function Get-HCCloudInstanceRebuildNetwork {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/rebuild_network (use the client area)"
}

