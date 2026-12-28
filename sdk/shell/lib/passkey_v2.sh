#!/usr/bin/env bash
# PasskeyV2: passkey-based MFA management
SCRIPT_DIR="${BASH_SOURCE[0]%/*}"
source "${SCRIPT_DIR}/http_client.sh"

# GET /api/passkeyv2/status/{user_type}/{user_id} - Get MFA status
get-mfa-status() {
    hc_unavailable "not available in the HiTechCloud User API: GET passkeyv2/status/{user_type}/{user_id} (use the client area)"
}

# GET /api/passkeyv2/credentials/{user_type}/{user_id} - List passkey credentials
list-credentials() {
    hc_unavailable "not available in the HiTechCloud User API: GET passkeyv2/credentials/{user_type}/{user_id} (use the client area)"
}

# POST /api/passkeyv2/credentials/{user_type}/{user_id}/delete - Delete credential
delete-credential() {
    hc_unavailable "not available in the HiTechCloud User API: POST passkeyv2/credentials/{user_type}/{user_id}/delete (use the client area)"
}

# POST /api/passkeyv2/email_otp/send - Send email OTP
send-email-otp() {
    hc_unavailable "not available in the HiTechCloud User API: POST passkeyv2/email_otp/send (use the client area)"
}

# POST /api/passkeyv2/email_otp/verify - Verify email OTP
verify-email-otp() {
    hc_unavailable "not available in the HiTechCloud User API: POST passkeyv2/email_otp/verify (use the client area)"
}

# POST /api/passkeyv2/disable/{user_type}/{user_id} - Disable MFA
disable-mfa() {
    hc_unavailable "not available in the HiTechCloud User API: POST passkeyv2/disable/{user_type}/{user_id} (use the client area)"
}

