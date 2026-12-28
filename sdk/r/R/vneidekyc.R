#' VNeIDEKYC: eKYC identity verification and organization verification
#' @param http HttpClient object
#' @return Resource object
#' @export
VNeIdeKycResource <- function(http) {
  env <- new.env(parent = emptyenv())
  env$http <- http
  class(env) <- "VNeIdeKycResource"
  env
}

#' GET /api/vneidekyc/ekyc/session - Start personal eKYC session
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
startPersonalEkyc <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET vneidekyc/ekyc/session (use the client area)")
}

#' GET /api/vneidekyc/ekyc/session/{session_hash} - Get eKYC session
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getEkycSession <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET vneidekyc/ekyc/session/{session_hash} (use the client area)")
}

#' GET /api/vneidekyc/ekyc/list/{client_id} - List client eKYC sessions
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
listClientSessions <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET vneidekyc/ekyc/list/{client_id} (use the client area)")
}

#' POST /api/vneidekyc/ekyc/{session_hash}/upload - Upload eKYC file
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
uploadFile <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/upload (use the client area)")
}

#' POST /api/vneidekyc/ekyc/{session_hash}/submit - Submit eKYC
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
submitEkyc <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/submit (use the client area)")
}

#' POST /api/vneidekyc/ekyc/{session_hash}/cancel - Cancel eKYC session
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
cancelSession <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/cancel (use the client area)")
}

#' POST /api/vneidekyc/ekyc/{session_hash}/accept - Admin: accept eKYC
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
acceptEkyc <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/accept (use the client area)")
}

#' POST /api/vneidekyc/ekyc/{session_hash}/reject - Admin: reject eKYC
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
rejectEkyc <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/ekyc/{session_hash}/reject (use the client area)")
}

#' POST /api/vneidekyc/org/lookup - Organization tax code lookup
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
lookupOrganization <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/org/lookup (use the client area)")
}

#' POST /api/vneidekyc/org/start - Start organization verification
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
startOrgVerification <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/org/start (use the client area)")
}

#' GET /api/vneidekyc/org/{org_hash} - Get organization record
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getOrganization <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET vneidekyc/org/{org_hash} (use the client area)")
}

#' POST /api/vneidekyc/org/{org_hash}/accept - Admin: accept organization
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
acceptOrganization <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/accept (use the client area)")
}

#' POST /api/vneidekyc/org/{org_hash}/reject - Admin: reject organization
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
rejectOrganization <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/org/{org_hash}/reject (use the client area)")
}

#' POST /api/vneidekyc/pdf/upload - Upload signed PDF
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
uploadSignedPdf <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: POST vneidekyc/pdf/upload (use the client area)")
}

#' GET /api/vneidekyc/pdf/{pdf_hash} - Get signed PDF record
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getSignedPdf <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET vneidekyc/pdf/{pdf_hash} (use the client area)")
}

#' GET /api/vneidekyc/client/{client_id}/status - Client verification status
#' @param self Resource object
#' @param ... Additional parameters
#' @return API response
getClientStatus <- function(self, ...) {
  hc_unavailable("not available in the HiTechCloud User API: GET vneidekyc/client/{client_id}/status (use the client area)")
}

