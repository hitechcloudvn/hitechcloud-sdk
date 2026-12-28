<?php

namespace HiTechCloud\SDK\Resources;

class VNeIdeKyc extends BaseResource
{
    /**
     * Start personal eKYC
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function startPersonalEkyc(array $params = []): array
    {
        return $this->notAvailable('VNeIdeKyc::startPersonalEkyc', 'GET vneidekyc/ekyc/session', 'use the client area');
    }

    /**
     * Get eKYC session
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getEkycSession(string $sessionHash): array
    {
        return $this->notAvailable('VNeIdeKyc::getEkycSession', 'GET vneidekyc/ekyc/session/{id}', 'use the client area');
    }

    /**
     * List client sessions
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function listClientSessions(int $clientId): array
    {
        return $this->notAvailable('VNeIdeKyc::listClientSessions', 'GET vneidekyc/ekyc/list/{id}', 'use the client area');
    }

    /**
     * Upload file
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function uploadFile(string $sessionHash, array $data): array
    {
        return $this->notAvailable('VNeIdeKyc::uploadFile', 'POST vneidekyc/ekyc/{id}/upload', 'use the client area');
    }

    /**
     * Submit eKYC
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function submitEkyc(string $sessionHash, array $data): array
    {
        return $this->notAvailable('VNeIdeKyc::submitEkyc', 'POST vneidekyc/ekyc/{id}/submit', 'use the client area');
    }

    /**
     * Cancel session
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function cancelSession(string $sessionHash): array
    {
        return $this->notAvailable('VNeIdeKyc::cancelSession', 'POST vneidekyc/ekyc/{id}/cancel', 'use the client area');
    }

    /**
     * Accept eKYC
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function acceptEkyc(string $sessionHash): array
    {
        return $this->notAvailable('VNeIdeKyc::acceptEkyc', 'POST vneidekyc/ekyc/{id}/accept', 'use the client area');
    }

    /**
     * Reject eKYC
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function rejectEkyc(string $sessionHash, array $data): array
    {
        return $this->notAvailable('VNeIdeKyc::rejectEkyc', 'POST vneidekyc/ekyc/{id}/reject', 'use the client area');
    }

    /**
     * Lookup organization
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function lookupOrganization(array $data): array
    {
        return $this->notAvailable('VNeIdeKyc::lookupOrganization', 'POST vneidekyc/org/lookup', 'use the client area');
    }

    /**
     * Start org verification
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function startOrgVerification(array $data): array
    {
        return $this->notAvailable('VNeIdeKyc::startOrgVerification', 'POST vneidekyc/org/start', 'use the client area');
    }

    /**
     * Get organization
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getOrganization(string $orgHash): array
    {
        return $this->notAvailable('VNeIdeKyc::getOrganization', 'GET vneidekyc/org/{id}', 'use the client area');
    }

    /**
     * Accept organization
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function acceptOrganization(string $orgHash): array
    {
        return $this->notAvailable('VNeIdeKyc::acceptOrganization', 'POST vneidekyc/org/{id}/accept', 'use the client area');
    }

    /**
     * Reject organization
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function rejectOrganization(string $orgHash, array $data): array
    {
        return $this->notAvailable('VNeIdeKyc::rejectOrganization', 'POST vneidekyc/org/{id}/reject', 'use the client area');
    }

    /**
     * Upload signed PDF
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function uploadSignedPdf(array $data): array
    {
        return $this->notAvailable('VNeIdeKyc::uploadSignedPdf', 'POST vneidekyc/pdf/upload', 'use the client area');
    }

    /**
     * Get signed PDF
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getSignedPdf(string $pdfHash): array
    {
        return $this->notAvailable('VNeIdeKyc::getSignedPdf', 'GET vneidekyc/pdf/{id}', 'use the client area');
    }

    /**
     * Get client status
     * @deprecated Not available in the HiTechCloud User API; always throws EndpointNotAvailableException.
     */
    public function getClientStatus(int $clientId): array
    {
        return $this->notAvailable('VNeIdeKyc::getClientStatus', 'GET vneidekyc/client/{id}/status', 'use the client area');
    }

}
