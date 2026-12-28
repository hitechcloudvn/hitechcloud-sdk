# VNeIDEKYC: eKYC identity verification and organization verification

function Get-HCVneidekycStartPersonalEkyc {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session (use the client area)"
}

function Get-HCVneidekycGetEkycSession {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session/{session_hash} (use the client area)"
}

function Get-HCVneidekycListClientSessions {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET vneidekyc/ekyc/list/{client_id} (use the client area)"
}

function Get-HCVneidekycUploadFile {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/upload (use the client area)"
}

function Get-HCVneidekycSubmitEkyc {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/submit (use the client area)"
}

function Get-HCVneidekycCancelSession {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/cancel (use the client area)"
}

function Get-HCVneidekycAcceptEkyc {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/accept (use the client area)"
}

function Get-HCVneidekycRejectEkyc {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/reject (use the client area)"
}

function Get-HCVneidekycLookupOrganization {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/org/lookup (use the client area)"
}

function Get-HCVneidekycStartOrgVerification {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/org/start (use the client area)"
}

function Get-HCVneidekycGetOrganization {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET vneidekyc/org/{org_hash} (use the client area)"
}

function Get-HCVneidekycAcceptOrganization {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/accept (use the client area)"
}

function Get-HCVneidekycRejectOrganization {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/reject (use the client area)"
}

function Get-HCVneidekycUploadSignedPdf {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: POST vneidekyc/pdf/upload (use the client area)"
}

function Get-HCVneidekycGetSignedPdf {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET vneidekyc/pdf/{pdf_hash} (use the client area)"
}

function Get-HCVneidekycGetClientStatus {
    [CmdletBinding()]
    param([hashtable]$Params = @{})
    throw "not available in the HiTechCloud User API: GET vneidekyc/client/{client_id}/status (use the client area)"
}

