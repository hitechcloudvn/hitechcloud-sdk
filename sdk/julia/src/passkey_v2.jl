# PasskeyV2: passkey-based MFA management
struct PasskeyV2Resource
    http::HttpClient
end

# GET /api/passkeyv2/status/{user_type}/{user_id} - Get MFA status
function get_mfa_status(r::PasskeyV2Resource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET passkeyv2/status/{user_type}/{user_id} (use the client area)")
end

# GET /api/passkeyv2/credentials/{user_type}/{user_id} - List passkey credentials
function list_credentials(r::PasskeyV2Resource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: GET passkeyv2/credentials/{user_type}/{user_id} (use the client area)")
end

# POST /api/passkeyv2/credentials/{user_type}/{user_id}/delete - Delete credential
function delete_credential(r::PasskeyV2Resource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: POST passkeyv2/credentials/{user_type}/{user_id}/delete (use the client area)")
end

# POST /api/passkeyv2/email_otp/send - Send email OTP
function send_email_otp(r::PasskeyV2Resource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: POST passkeyv2/email_otp/send (use the client area)")
end

# POST /api/passkeyv2/email_otp/verify - Verify email OTP
function verify_email_otp(r::PasskeyV2Resource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: POST passkeyv2/email_otp/verify (use the client area)")
end

# POST /api/passkeyv2/disable/{user_type}/{user_id} - Disable MFA
function disable_mfa(r::PasskeyV2Resource; kwargs...)
    params = Dict(kwargs)
    hc_unavailable("not available in the HiTechCloud User API: POST passkeyv2/disable/{user_type}/{user_id} (use the client area)")
end
