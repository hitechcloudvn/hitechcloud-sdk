"""EmailMfaV2 resource (6 endpoints)"""

from .base import BaseResource


class EmailMfaV2Resource(BaseResource):
    """EmailMfaV2: email-based MFA management"""

    def get_mfa_status(self, user_type: str, user_id: int) -> dict:
        """Deprecated: GET email_mfa_v2/status/{user_type}/{user_id} is not in the User API; raises EndpointNotAvailableError.

        Get MFA status
        """
        self._not_available("EmailMfaV2.get_mfa_status", "GET email_mfa_v2/status/{user_type}/{user_id}", "use the client area")

    def send_code(self, **kwargs) -> dict:
        """Deprecated: POST email_mfa_v2/send is not in the User API; raises EndpointNotAvailableError.

        Send one-time code
        """
        self._not_available("EmailMfaV2.send_code", "POST email_mfa_v2/send", "use the client area")

    def verify_code(self, **kwargs) -> dict:
        """Deprecated: POST email_mfa_v2/verify is not in the User API; raises EndpointNotAvailableError.

        Verify one-time code
        """
        self._not_available("EmailMfaV2.verify_code", "POST email_mfa_v2/verify", "use the client area")

    def list_active_codes(self, user_type: str, user_id: int) -> dict:
        """Deprecated: GET email_mfa_v2/list/{user_type}/{user_id} is not in the User API; raises EndpointNotAvailableError.

        List active codes
        """
        self._not_available("EmailMfaV2.list_active_codes", "GET email_mfa_v2/list/{user_type}/{user_id}", "use the client area")

    def revoke_all_codes(self, **kwargs) -> dict:
        """Deprecated: POST email_mfa_v2/revokeall is not in the User API; raises EndpointNotAvailableError.

        Revoke all active codes
        """
        self._not_available("EmailMfaV2.revoke_all_codes", "POST email_mfa_v2/revokeall", "use the client area")

    def disable_mfa(self) -> dict:
        """Deprecated: POST email_mfa_v2/disable is not in the User API; raises EndpointNotAvailableError.

        Disable MFA entirely
        """
        self._not_available("EmailMfaV2.disable_mfa", "POST email_mfa_v2/disable", "use the client area")
