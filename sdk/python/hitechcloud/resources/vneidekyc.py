"""VNeIDEKYC resource (16 endpoints)"""

from .base import BaseResource


class VNeIdeKycResource(BaseResource):
    """VNeIDEKYC: eKYC identity verification and organization verification"""

    # --- Personal eKYC ---
    def start_personal_ekyc(self, **kwargs) -> dict:
        """Deprecated: GET vneidekyc/ekyc/session is not in the User API; raises EndpointNotAvailableError.

        Start personal eKYC session
        """
        self._not_available("VNeIdeKyc.start_personal_ekyc", "GET vneidekyc/ekyc/session", "use the client area")

    def get_ekyc_session(self, session_hash: str) -> dict:
        """Deprecated: GET vneidekyc/ekyc/session/{session_hash} is not in the User API; raises EndpointNotAvailableError.

        Get eKYC session
        """
        self._not_available("VNeIdeKyc.get_ekyc_session", "GET vneidekyc/ekyc/session/{session_hash}", "use the client area")

    def list_client_sessions(self, client_id: int) -> dict:
        """Deprecated: GET vneidekyc/ekyc/list/{client_id} is not in the User API; raises EndpointNotAvailableError.

        List client eKYC sessions
        """
        self._not_available("VNeIdeKyc.list_client_sessions", "GET vneidekyc/ekyc/list/{client_id}", "use the client area")

    def upload_file(self, session_hash: str, **kwargs) -> dict:
        """Deprecated: POST vneidekyc/ekyc/{session_hash}/upload is not in the User API; raises EndpointNotAvailableError.

        Upload eKYC file
        """
        self._not_available("VNeIdeKyc.upload_file", "POST vneidekyc/ekyc/{session_hash}/upload", "use the client area")

    def submit_ekyc(self, session_hash: str, **kwargs) -> dict:
        """Deprecated: POST vneidekyc/ekyc/{session_hash}/submit is not in the User API; raises EndpointNotAvailableError.

        Submit eKYC
        """
        self._not_available("VNeIdeKyc.submit_ekyc", "POST vneidekyc/ekyc/{session_hash}/submit", "use the client area")

    def cancel_session(self, session_hash: str) -> dict:
        """Deprecated: POST vneidekyc/ekyc/{session_hash}/cancel is not in the User API; raises EndpointNotAvailableError.

        Cancel eKYC session
        """
        self._not_available("VNeIdeKyc.cancel_session", "POST vneidekyc/ekyc/{session_hash}/cancel", "use the client area")

    def accept_ekyc(self, session_hash: str) -> dict:
        """Deprecated: POST vneidekyc/ekyc/{session_hash}/accept is not in the User API; raises EndpointNotAvailableError.

        Admin: accept eKYC
        """
        self._not_available("VNeIdeKyc.accept_ekyc", "POST vneidekyc/ekyc/{session_hash}/accept", "use the client area")

    def reject_ekyc(self, session_hash: str, rejection_reason: str) -> dict:
        """Deprecated: POST vneidekyc/ekyc/{session_hash}/reject is not in the User API; raises EndpointNotAvailableError.

        Admin: reject eKYC
        """
        self._not_available("VNeIdeKyc.reject_ekyc", "POST vneidekyc/ekyc/{session_hash}/reject", "use the client area")

    # --- Organization Verification ---
    def lookup_organization(self, tax_code: str) -> dict:
        """Deprecated: POST vneidekyc/org/lookup is not in the User API; raises EndpointNotAvailableError.

        Organization tax code lookup
        """
        self._not_available("VNeIdeKyc.lookup_organization", "POST vneidekyc/org/lookup", "use the client area")

    def start_org_verification(self, **kwargs) -> dict:
        """Deprecated: POST vneidekyc/org/start is not in the User API; raises EndpointNotAvailableError.

        Start organization verification
        """
        self._not_available("VNeIdeKyc.start_org_verification", "POST vneidekyc/org/start", "use the client area")

    def get_organization(self, org_hash: str) -> dict:
        """Deprecated: GET vneidekyc/org/{org_hash} is not in the User API; raises EndpointNotAvailableError.

        Get organization record
        """
        self._not_available("VNeIdeKyc.get_organization", "GET vneidekyc/org/{org_hash}", "use the client area")

    def accept_organization(self, org_hash: str) -> dict:
        """Deprecated: POST vneidekyc/org/{org_hash}/accept is not in the User API; raises EndpointNotAvailableError.

        Admin: accept organization
        """
        self._not_available("VNeIdeKyc.accept_organization", "POST vneidekyc/org/{org_hash}/accept", "use the client area")

    def reject_organization(self, org_hash: str, rejection_reason: str) -> dict:
        """Deprecated: POST vneidekyc/org/{org_hash}/reject is not in the User API; raises EndpointNotAvailableError.

        Admin: reject organization
        """
        self._not_available("VNeIdeKyc.reject_organization", "POST vneidekyc/org/{org_hash}/reject", "use the client area")

    # --- PDF ---
    def upload_signed_pdf(self, **kwargs) -> dict:
        """Deprecated: POST vneidekyc/pdf/upload is not in the User API; raises EndpointNotAvailableError.

        Upload signed PDF
        """
        self._not_available("VNeIdeKyc.upload_signed_pdf", "POST vneidekyc/pdf/upload", "use the client area")

    def get_signed_pdf(self, pdf_hash: str) -> dict:
        """Deprecated: GET vneidekyc/pdf/{pdf_hash} is not in the User API; raises EndpointNotAvailableError.

        Get signed PDF record
        """
        self._not_available("VNeIdeKyc.get_signed_pdf", "GET vneidekyc/pdf/{pdf_hash}", "use the client area")

    # --- Client Status ---
    def get_client_status(self, client_id: int) -> dict:
        """Deprecated: GET vneidekyc/client/{client_id}/status is not in the User API; raises EndpointNotAvailableError.

        Client verification status
        """
        self._not_available("VNeIdeKyc.get_client_status", "GET vneidekyc/client/{client_id}/status", "use the client area")
