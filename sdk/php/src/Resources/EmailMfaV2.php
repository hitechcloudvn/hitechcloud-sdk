<?php

namespace HiTechCloud\SDK\Resources;

class EmailMfaV2 extends BaseResource
{
    /**
     * Get MFA status
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getMfaStatus(string $userType, int $userId): array
    {
        return $this->notAvailable('EmailMfaV2::getMfaStatus', 'GET email_mfa_v2/status/{user_type}/{user_id}', 'use the client area');
    }

    /**
     * Send code
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function sendCode(array $data): array
    {
        return $this->notAvailable('EmailMfaV2::sendCode', 'POST email_mfa_v2/send', 'use the client area');
    }

    /**
     * Verify code
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function verifyCode(array $data): array
    {
        return $this->notAvailable('EmailMfaV2::verifyCode', 'POST email_mfa_v2/verify', 'use the client area');
    }

    /**
     * List active codes
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function listActiveCodes(string $userType, int $userId): array
    {
        return $this->notAvailable('EmailMfaV2::listActiveCodes', 'GET email_mfa_v2/list/{user_type}/{user_id}', 'use the client area');
    }

    /**
     * Revoke all codes
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function revokeAllCodes(array $data): array
    {
        return $this->notAvailable('EmailMfaV2::revokeAllCodes', 'POST email_mfa_v2/revokeall', 'use the client area');
    }

    /**
     * Disable MFA
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function disableMfa(): array
    {
        return $this->notAvailable('EmailMfaV2::disableMfa', 'POST email_mfa_v2/disable', 'use the client area');
    }

}
