(** VNeIDEKYC: eKYC identity verification and organization verification *)

(** GET /api/vneidekyc/ekyc/session - Start personal eKYC session *)
let start_personal_ekyc _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session (use the client area)"

(** GET /api/vneidekyc/ekyc/session/{session_hash} - Get eKYC session *)
let get_ekyc_session _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session/{session_hash} (use the client area)"

(** GET /api/vneidekyc/ekyc/list/{client_id} - List client eKYC sessions *)
let list_client_sessions _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/list/{client_id} (use the client area)"

(** POST /api/vneidekyc/ekyc/{session_hash}/upload - Upload eKYC file *)
let upload_file _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/upload (use the client area)"

(** POST /api/vneidekyc/ekyc/{session_hash}/submit - Submit eKYC *)
let submit_ekyc _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/submit (use the client area)"

(** POST /api/vneidekyc/ekyc/{session_hash}/cancel - Cancel eKYC session *)
let cancel_session _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/cancel (use the client area)"

(** POST /api/vneidekyc/ekyc/{session_hash}/accept - Admin: accept eKYC *)
let accept_ekyc _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/accept (use the client area)"

(** POST /api/vneidekyc/ekyc/{session_hash}/reject - Admin: reject eKYC *)
let reject_ekyc _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/reject (use the client area)"

(** POST /api/vneidekyc/org/lookup - Organization tax code lookup *)
let lookup_organization _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/lookup (use the client area)"

(** POST /api/vneidekyc/org/start - Start organization verification *)
let start_org_verification _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/start (use the client area)"

(** GET /api/vneidekyc/org/{org_hash} - Get organization record *)
let get_organization _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET vneidekyc/org/{org_hash} (use the client area)"

(** POST /api/vneidekyc/org/{org_hash}/accept - Admin: accept organization *)
let accept_organization _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/accept (use the client area)"

(** POST /api/vneidekyc/org/{org_hash}/reject - Admin: reject organization *)
let reject_organization _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/reject (use the client area)"

(** POST /api/vneidekyc/pdf/upload - Upload signed PDF *)
let upload_signed_pdf _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: POST vneidekyc/pdf/upload (use the client area)"

(** GET /api/vneidekyc/pdf/{pdf_hash} - Get signed PDF record *)
let get_signed_pdf _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET vneidekyc/pdf/{pdf_hash} (use the client area)"

(** GET /api/vneidekyc/client/{client_id}/status - Client verification status *)
let get_client_status _client _params =
  Http_client.unavailable "not available in the HiTechCloud User API: GET vneidekyc/client/{client_id}/status (use the client area)"

