# EmailMfaV2: email-based MFA management

function Get-HCEmailMfaV2GetMfaStatus {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET email_mfa_v2/status/{user_type}/{user_id} (use the client area)"
}

function Get-HCEmailMfaV2SendCode {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST email_mfa_v2/send (use the client area)"
}

function Get-HCEmailMfaV2VerifyCode {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST email_mfa_v2/verify (use the client area)"
}

function Get-HCEmailMfaV2ListActiveCodes {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET email_mfa_v2/list/{user_type}/{user_id} (use the client area)"
}

function Get-HCEmailMfaV2RevokeAllCodes {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST email_mfa_v2/revokeall (use the client area)"
}

function Get-HCEmailMfaV2DisableMfa {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST email_mfa_v2/disable (use the client area)"
}

