#!/usr/bin/env bash
# VNeIDEKYC: eKYC identity verification and organization verification
SCRIPT_DIR="${BASH_SOURCE[0]%/*}"
source "${SCRIPT_DIR}/http_client.sh"

# GET /api/vneidekyc/ekyc/session - Start personal eKYC session
start-personal-ekyc() {
    hc_unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session (use the client area)"
}

# GET /api/vneidekyc/ekyc/session/{session_hash} - Get eKYC session
get-ekyc-session() {
    hc_unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session/{session_hash} (use the client area)"
}

# GET /api/vneidekyc/ekyc/list/{client_id} - List client eKYC sessions
list-client-sessions() {
    hc_unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/list/{client_id} (use the client area)"
}

# POST /api/vneidekyc/ekyc/{session_hash}/upload - Upload eKYC file
upload-file() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/upload (use the client area)"
}

# POST /api/vneidekyc/ekyc/{session_hash}/submit - Submit eKYC
submit-ekyc() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/submit (use the client area)"
}

# POST /api/vneidekyc/ekyc/{session_hash}/cancel - Cancel eKYC session
cancel-session() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/cancel (use the client area)"
}

# POST /api/vneidekyc/ekyc/{session_hash}/accept - Admin: accept eKYC
accept-ekyc() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/accept (use the client area)"
}

# POST /api/vneidekyc/ekyc/{session_hash}/reject - Admin: reject eKYC
reject-ekyc() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/reject (use the client area)"
}

# POST /api/vneidekyc/org/lookup - Organization tax code lookup
lookup-organization() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/lookup (use the client area)"
}

# POST /api/vneidekyc/org/start - Start organization verification
start-org-verification() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/start (use the client area)"
}

# GET /api/vneidekyc/org/{org_hash} - Get organization record
get-organization() {
    hc_unavailable "not available in the HiTechCloud User API: GET vneidekyc/org/{org_hash} (use the client area)"
}

# POST /api/vneidekyc/org/{org_hash}/accept - Admin: accept organization
accept-organization() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/accept (use the client area)"
}

# POST /api/vneidekyc/org/{org_hash}/reject - Admin: reject organization
reject-organization() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/reject (use the client area)"
}

# POST /api/vneidekyc/pdf/upload - Upload signed PDF
upload-signed-pdf() {
    hc_unavailable "not available in the HiTechCloud User API: POST vneidekyc/pdf/upload (use the client area)"
}

# GET /api/vneidekyc/pdf/{pdf_hash} - Get signed PDF record
get-signed-pdf() {
    hc_unavailable "not available in the HiTechCloud User API: GET vneidekyc/pdf/{pdf_hash} (use the client area)"
}

# GET /api/vneidekyc/client/{client_id}/status - Client verification status
get-client-status() {
    hc_unavailable "not available in the HiTechCloud User API: GET vneidekyc/client/{client_id}/status (use the client area)"
}

