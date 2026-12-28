# HiTechCloud hitechcloud-sdk SDK (v1 PowerShell module, version 2.3.0)
#
# Paths contain {name} placeholders filled from -Params, e.g.
#   Get-HCServicesGetServiceDetails -Params @{ id = 123 }
# The remaining entries are the query string (GET/DELETE) or the JSON body (POST/PUT).

$Script:SdkVersion = "2.3.0"
# v1 paths already start with /api
$Script:BaseUrlProduction = "https://api.hitechcloud.vn"
$Script:BaseUrlOte = "https://ote.hitechcloud.vn"
$Script:BaseUrl = $Script:BaseUrlProduction
$Script:Token = $null
$Script:Timeout = 30

function New-HiTechCloudClient {
    [CmdletBinding()]
    param(
        [string]$BaseUrl,
        [ValidateSet("production", "ote")]
        [string]$Environment = "production",
        [string]$Token,
        [int]$Timeout = 30
    )
    if ($BaseUrl) { $Script:BaseUrl = $BaseUrl }
    elseif ($Environment -eq "ote") { $Script:BaseUrl = $Script:BaseUrlOte }
    else { $Script:BaseUrl = $Script:BaseUrlProduction }
    $Script:Token = $Token
    $Script:Timeout = $Timeout
}

$Script:PowerActions = @{
    poweron = "poweron"; on = "poweron"; start = "poweron"
    poweroff = "poweroff"; off = "poweroff"; stop = "poweroff"; shutdown = "poweroff"
    reboot = "reboot"; restart = "reboot"; reset = "reboot"
}

function Invoke-HCRequest {
    [CmdletBinding()]
    param([string]$Method, [string]$Path, [hashtable]$Body, [hashtable]$Params)
    $rest = @{}
    if ($Params) { foreach ($k in $Params.Keys) { if ($null -ne $Params[$k]) { $rest[$k] = $Params[$k] } } }
    foreach ($m in [regex]::Matches($Path, '\{([A-Za-z_][A-Za-z0-9_]*)\}')) {
        $key = $m.Groups[1].Value
        if (-not $rest.ContainsKey($key) -or "$($rest[$key])" -eq "") {
            throw [System.ArgumentException]::new("missing path parameter '$key' for $Path (pass -Params @{ $key = ... })")
        }
        $value = "$($rest[$key])"
        if ($key -eq "action") {
            $norm = $Script:PowerActions[$value.ToLowerInvariant()]
            if (-not $norm) { throw [System.ArgumentException]::new("unsupported power action '$value' (use poweron, poweroff or reboot)") }
            $value = $norm
        }
        $Path = $Path.Replace("{$key}", [uri]::EscapeDataString($value))
        $rest.Remove($key)
    }
    $url = "$($Script:BaseUrl)$Path"
    $headers = @{ "Accept" = "application/json"; "User-Agent" = "hitechcloud-sdk-powershell/$($Script:SdkVersion)" }
    if ($Script:Token) { $headers['Authorization'] = "Bearer $($Script:Token)" }
    $splat = @{ Uri = $url; Method = $Method; Headers = $headers; TimeoutSec = $Script:Timeout; ContentType = "application/json" }
    if ($Method -in @("POST", "PUT")) {
        if (-not $Body) { $Body = $rest }
        $splat.Body = ($Body | ConvertTo-Json -Depth 10)
    } elseif ($rest.Count -gt 0) {
        $qs = ($rest.GetEnumerator() | ForEach-Object { "$([uri]::EscapeDataString([string]$_.Key))=$([uri]::EscapeDataString([string]$_.Value))" }) -join "&"
        $splat.Uri = "$($url)?$($qs)"
    }
    Invoke-RestMethod @splat
}
# Resource functions are loaded into this module's scope so they can use Invoke-HCRequest.
foreach ($name in @("affiliate", "affiliates_advanced", "ai_factory", "auth", "bare_metal", "billing", "cart", "ceph_s3", "cloud_gpu", "cloud_instance", "cloud_service", "cloud_vm", "collocation", "contacts", "dns", "dns_manage", "domains", "email_mfa_v2", "hosting", "ipam", "location_v2", "network_services", "notifications", "partner", "passkey_v2", "pmg", "proxmox", "proxmox_backup", "service_status", "services", "ssl", "support", "url_shortener", "users", "vcloudstack", "virtualizor", "vneidekyc", "will_expired")) {
    . ([ScriptBlock]::Create((Get-Content -Raw -Path (Join-Path $PSScriptRoot "$name.psm1"))))
}

Export-ModuleMember -Function *-HC*, New-HiTechCloudClient
