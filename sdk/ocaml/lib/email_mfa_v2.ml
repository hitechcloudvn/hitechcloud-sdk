(** EmailMfaV2: email-based MFA management *)

(** GET /api/email_mfa_v2/status/{user_type}/{user_id} - Get MFA status *)
let get_mfa_status _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET email_mfa_v2/status/{user_type}/{user_id} (use the client area)"

(** POST /api/email_mfa_v2/send - Send one-time code *)
let send_code _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST email_mfa_v2/send (use the client area)"

(** POST /api/email_mfa_v2/verify - Verify one-time code *)
let verify_code _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST email_mfa_v2/verify (use the client area)"

(** GET /api/email_mfa_v2/list/{user_type}/{user_id} - List active codes *)
let list_active_codes _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET email_mfa_v2/list/{user_type}/{user_id} (use the client area)"

(** POST /api/email_mfa_v2/revokeall - Revoke all active codes *)
let revoke_all_codes _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST email_mfa_v2/revokeall (use the client area)"

(** POST /api/email_mfa_v2/disable - Disable MFA entirely *)
let disable_mfa _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST email_mfa_v2/disable (use the client area)"

