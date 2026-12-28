(ns hitechcloud.sdk.vneidekyc
  (:require [hitechcloud.sdk.http-client :as http]))

;; VNeIDEKYC: eKYC identity verification and organization verification

(defn start_personal_ekyc "GET /api/vneidekyc/ekyc/session - Start personal eKYC session" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session (use the client area)"))

(defn get_ekyc_session "GET /api/vneidekyc/ekyc/session/{session_hash} - Get eKYC session" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/session/{session_hash} (use the client area)"))

(defn list_client_sessions "GET /api/vneidekyc/ekyc/list/{client_id} - List client eKYC sessions" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET vneidekyc/ekyc/list/{client_id} (use the client area)"))

(defn upload_file "POST /api/vneidekyc/ekyc/{session_hash}/upload - Upload eKYC file" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/upload (use the client area)"))

(defn submit_ekyc "POST /api/vneidekyc/ekyc/{session_hash}/submit - Submit eKYC" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/submit (use the client area)"))

(defn cancel_session "POST /api/vneidekyc/ekyc/{session_hash}/cancel - Cancel eKYC session" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/cancel (use the client area)"))

(defn accept_ekyc "POST /api/vneidekyc/ekyc/{session_hash}/accept - Admin: accept eKYC" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/accept (use the client area)"))

(defn reject_ekyc "POST /api/vneidekyc/ekyc/{session_hash}/reject - Admin: reject eKYC" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/reject (use the client area)"))

(defn lookup_organization "POST /api/vneidekyc/org/lookup - Organization tax code lookup" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/lookup (use the client area)"))

(defn start_org_verification "POST /api/vneidekyc/org/start - Start organization verification" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/start (use the client area)"))

(defn get_organization "GET /api/vneidekyc/org/{org_hash} - Get organization record" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET vneidekyc/org/{org_hash} (use the client area)"))

(defn accept_organization "POST /api/vneidekyc/org/{org_hash}/accept - Admin: accept organization" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/accept (use the client area)"))

(defn reject_organization "POST /api/vneidekyc/org/{org_hash}/reject - Admin: reject organization" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/reject (use the client area)"))

(defn upload_signed_pdf "POST /api/vneidekyc/pdf/upload - Upload signed PDF" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: POST vneidekyc/pdf/upload (use the client area)"))

(defn get_signed_pdf "GET /api/vneidekyc/pdf/{pdf_hash} - Get signed PDF record" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET vneidekyc/pdf/{pdf_hash} (use the client area)"))

(defn get_client_status "GET /api/vneidekyc/client/{client_id}/status - Client verification status" [client & [params]] (http/unavailable "not available in the HiTechCloud User API: GET vneidekyc/client/{client_id}/status (use the client area)"))

