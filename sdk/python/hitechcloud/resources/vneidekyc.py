"""VNeIDEKYC resource (16 endpoints)"""

from .base import BaseResource


class VNeIdeKycResource(BaseResource):
    """VNeIDEKYC: eKYC identity verification and organization verification"""

    # --- Personal eKYC ---
    def start_personal_ekyc(self, **kwargs) -> dict:
        """GET /vneidekyc/ekyc/session - Start personal eKYC session"""
        return self._http.get("/vneidekyc/ekyc/session", kwargs)

    def get_ekyc_session(self, session_hash: str) -> dict:
        """GET /vneidekyc/ekyc/session/{session_hash} - Get eKYC session"""
        return self._http.get(f"/vneidekyc/ekyc/session/{session_hash}")

    def list_client_sessions(self, client_id: int) -> dict:
        """GET /vneidekyc/ekyc/list/{client_id} - List client eKYC sessions"""
        return self._http.get(f"/vneidekyc/ekyc/list/{client_id}")

    def upload_file(self, session_hash: str, **kwargs) -> dict:
        """POST /vneidekyc/ekyc/{session_hash}/upload - Upload eKYC file"""
        return self._http.post(f"/vneidekyc/ekyc/{session_hash}/upload", kwargs)

    def submit_ekyc(self, session_hash: str, **kwargs) -> dict:
        """POST /vneidekyc/ekyc/{session_hash}/submit - Submit eKYC"""
        return self._http.post(f"/vneidekyc/ekyc/{session_hash}/submit", kwargs)

    def cancel_session(self, session_hash: str) -> dict:
        """POST /vneidekyc/ekyc/{session_hash}/cancel - Cancel eKYC session"""
        return self._http.post(f"/vneidekyc/ekyc/{session_hash}/cancel")

    def accept_ekyc(self, session_hash: str) -> dict:
        """POST /vneidekyc/ekyc/{session_hash}/accept - Admin: accept eKYC"""
        return self._http.post(f"/vneidekyc/ekyc/{session_hash}/accept")

    def reject_ekyc(self, session_hash: str, rejection_reason: str) -> dict:
        """POST /vneidekyc/ekyc/{session_hash}/reject - Admin: reject eKYC"""
        return self._http.post(f"/vneidekyc/ekyc/{session_hash}/reject", {"rejection_reason": rejection_reason})

    # --- Organization Verification ---
    def lookup_organization(self, tax_code: str) -> dict:
        """POST /vneidekyc/org/lookup - Organization tax code lookup"""
        return self._http.post("/vneidekyc/org/lookup", {"tax_code": tax_code})

    def start_org_verification(self, **kwargs) -> dict:
        """POST /vneidekyc/org/start - Start organization verification"""
        return self._http.post("/vneidekyc/org/start", kwargs)

    def get_organization(self, org_hash: str) -> dict:
        """GET /vneidekyc/org/{org_hash} - Get organization record"""
        return self._http.get(f"/vneidekyc/org/{org_hash}")

    def accept_organization(self, org_hash: str) -> dict:
        """POST /vneidekyc/org/{org_hash}/accept - Admin: accept organization"""
        return self._http.post(f"/vneidekyc/org/{org_hash}/accept")

    def reject_organization(self, org_hash: str, rejection_reason: str) -> dict:
        """POST /vneidekyc/org/{org_hash}/reject - Admin: reject organization"""
        return self._http.post(f"/vneidekyc/org/{org_hash}/reject", {"rejection_reason": rejection_reason})

    # --- PDF ---
    def upload_signed_pdf(self, **kwargs) -> dict:
        """POST /vneidekyc/pdf/upload - Upload signed PDF"""
        return self._http.post("/vneidekyc/pdf/upload", kwargs)

    def get_signed_pdf(self, pdf_hash: str) -> dict:
        """GET /vneidekyc/pdf/{pdf_hash} - Get signed PDF record"""
        return self._http.get(f"/vneidekyc/pdf/{pdf_hash}")

    # --- Client Status ---
    def get_client_status(self, client_id: int) -> dict:
        """GET /vneidekyc/client/{client_id}/status - Client verification status"""
        return self._http.get(f"/vneidekyc/client/{client_id}/status")
