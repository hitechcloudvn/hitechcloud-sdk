"""PasskeyV2 resource (6 endpoints)"""

from .base import BaseResource


class PasskeyV2Resource(BaseResource):
    """PasskeyV2: passkey-based MFA management"""

    def get_mfa_status(self, user_type: str, user_id: int) -> dict:
        """Deprecated: GET passkeyv2/status/{user_type}/{user_id} is not in the User API; raises EndpointNotAvailableError.

        Get MFA status
        """
        self._not_available("PasskeyV2.get_mfa_status", "GET passkeyv2/status/{user_type}/{user_id}", "use the client area")

    def list_credentials(self, user_type: str, user_id: int) -> dict:
        """Deprecated: GET passkeyv2/credentials/{user_type}/{user_id} is not in the User API; raises EndpointNotAvailableError.

        List passkey credentials
        """
        self._not_available("PasskeyV2.list_credentials", "GET passkeyv2/credentials/{user_type}/{user_id}", "use the client area")

    def delete_credential(self, user_type: str, user_id: int, **kwargs) -> dict:
        """Deprecated: POST passkeyv2/credentials/{user_type}/{user_id}/delete is not in the User API; raises EndpointNotAvailableError.

        Delete credential
        """
        self._not_available("PasskeyV2.delete_credential", "POST passkeyv2/credentials/{user_type}/{user_id}/delete", "use the client area")

    def send_email_otp(self, **kwargs) -> dict:
        """Deprecated: POST passkeyv2/email_otp/send is not in the User API; raises EndpointNotAvailableError.

        Send email OTP
        """
        self._not_available("PasskeyV2.send_email_otp", "POST passkeyv2/email_otp/send", "use the client area")

    def verify_email_otp(self, **kwargs) -> dict:
        """Deprecated: POST passkeyv2/email_otp/verify is not in the User API; raises EndpointNotAvailableError.

        Verify email OTP
        """
        self._not_available("PasskeyV2.verify_email_otp", "POST passkeyv2/email_otp/verify", "use the client area")

    def disable_mfa(self, user_type: str, user_id: int) -> dict:
        """Deprecated: POST passkeyv2/disable/{user_type}/{user_id} is not in the User API; raises EndpointNotAvailableError.

        Disable MFA
        """
        self._not_available("PasskeyV2.disable_mfa", "POST passkeyv2/disable/{user_type}/{user_id}", "use the client area")
