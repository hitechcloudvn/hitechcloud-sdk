<?php

namespace HiTechCloud\SDK\Resources;

class Partner extends BaseResource
{
    /**
     * Get partner info
     */
    public function getPartnerInfo(): array
    {
        return $this->http->get('/partner');
    }

    /**
     * Apply
     */
    public function apply(array $data): array
    {
        return $this->http->post('/partner/apply', $data);
    }

    /**
     * List tiers
     */
    public function listTiers(): array
    {
        return $this->http->get('/partner/tiers');
    }

    /**
     * Get pricing
     */
    public function getPricing(): array
    {
        return $this->http->get('/partner/pricing');
    }

    /**
     * List customers
     */
    public function listCustomers(): array
    {
        return $this->http->get('/partner/customers');
    }

    /**
     * Get earnings
     */
    public function getEarnings(): array
    {
        return $this->http->get('/partner/earnings');
    }

    /**
     * Get wallet
     */
    public function getWallet(): array
    {
        return $this->http->get('/partner/wallet');
    }

    /**
     * List payouts
     */
    public function listPayouts(): array
    {
        return $this->http->get('/partner/payouts');
    }

    /**
     * Request payout
     */
    public function requestPayout(array $data): array
    {
        return $this->http->post('/partner/payouts', $data);
    }

    /**
     * List leads
     */
    public function listLeads(): array
    {
        return $this->http->get('/partner/leads');
    }

    /**
     * Create lead
     */
    public function createLead(array $data): array
    {
        return $this->http->post('/partner/leads', $data);
    }

    /**
     * Get referral
     */
    public function getReferral(): array
    {
        return $this->http->get('/partner/referral');
    }

    /**
     * Get rates
     */
    public function getRates(): array
    {
        return $this->http->get('/partner/rates');
    }

}
