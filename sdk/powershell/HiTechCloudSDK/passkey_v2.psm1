# PasskeyV2: passkey-based MFA management

function Get-HCPasskeyV2GetMfaStatus {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET passkeyv2/status/{user_type}/{user_id} (use the client area)"
}

function Get-HCPasskeyV2ListCredentials {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET passkeyv2/credentials/{user_type}/{user_id} (use the client area)"
}

function Get-HCPasskeyV2DeleteCredential {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST passkeyv2/credentials/{user_type}/{user_id}/delete (use the client area)"
}

function Get-HCPasskeyV2SendEmailOtp {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST passkeyv2/email_otp/send (use the client area)"
}

function Get-HCPasskeyV2VerifyEmailOtp {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST passkeyv2/email_otp/verify (use the client area)"
}

function Get-HCPasskeyV2DisableMfa {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST passkeyv2/disable/{user_type}/{user_id} (use the client area)"
}

