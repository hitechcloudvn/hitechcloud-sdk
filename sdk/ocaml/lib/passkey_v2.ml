(** PasskeyV2: passkey-based MFA management *)

(** GET /api/passkeyv2/status/{user_type}/{user_id} - Get MFA status *)
let get_mfa_status _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET passkeyv2/status/{user_type}/{user_id} (use the client area)"

(** GET /api/passkeyv2/credentials/{user_type}/{user_id} - List passkey credentials *)
let list_credentials _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET passkeyv2/credentials/{user_type}/{user_id} (use the client area)"

(** POST /api/passkeyv2/credentials/{user_type}/{user_id}/delete - Delete credential *)
let delete_credential _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST passkeyv2/credentials/{user_type}/{user_id}/delete (use the client area)"

(** POST /api/passkeyv2/email_otp/send - Send email OTP *)
let send_email_otp _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST passkeyv2/email_otp/send (use the client area)"

(** POST /api/passkeyv2/email_otp/verify - Verify email OTP *)
let verify_email_otp _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST passkeyv2/email_otp/verify (use the client area)"

(** POST /api/passkeyv2/disable/{user_type}/{user_id} - Disable MFA *)
let disable_mfa _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST passkeyv2/disable/{user_type}/{user_id} (use the client area)"

