<?php

namespace HiTechCloud\SDK\Resources;

class PasskeyV2 extends BaseResource
{
    /**
     * Get MFA status
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getMfaStatus(string $userType, int $userId): array
    {
        return $this->notAvailable('PasskeyV2::getMfaStatus', 'GET passkeyv2/status/{user_type}/{user_id}', 'use the client area');
    }

    /**
     * List credentials
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function listCredentials(string $userType, int $userId): array
    {
        return $this->notAvailable('PasskeyV2::listCredentials', 'GET passkeyv2/credentials/{user_type}/{user_id}', 'use the client area');
    }

    /**
     * Delete credential
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function deleteCredential(string $userType, int $userId, array $data): array
    {
        return $this->notAvailable('PasskeyV2::deleteCredential', 'POST passkeyv2/credentials/{user_type}/{user_id}/delete', 'use the client area');
    }

    /**
     * Send email OTP
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function sendEmailOtp(array $data): array
    {
        return $this->notAvailable('PasskeyV2::sendEmailOtp', 'POST passkeyv2/email_otp/send', 'use the client area');
    }

    /**
     * Verify email OTP
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function verifyEmailOtp(array $data): array
    {
        return $this->notAvailable('PasskeyV2::verifyEmailOtp', 'POST passkeyv2/email_otp/verify', 'use the client area');
    }

    /**
     * Disable MFA
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function disableMfa(string $userType, int $userId): array
    {
        return $this->notAvailable('PasskeyV2::disableMfa', 'POST passkeyv2/disable/{user_type}/{user_id}', 'use the client area');
    }

}
