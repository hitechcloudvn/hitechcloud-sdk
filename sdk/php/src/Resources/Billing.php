<?php

namespace HiTechCloud\SDK\Resources;

class Billing extends BaseResource
{
    /**
     * Get balance
     */
    public function getBalance(): array
    {
        return $this->http->get('/balance');
    }

    /**
     * List invoices
     */
    public function listInvoices(array $params = []): array
    {
        return $this->http->get('/invoice', $params);
    }

    /**
     * Get invoice
     */
    public function getInvoice(int $invoiceId): array
    {
        return $this->http->get('/invoice/' . $invoiceId);
    }

    /**
     * Apply credit
     */
    public function applyCredit(int $invoiceId, array $data): array
    {
        return $this->http->post('/invoice/' . $invoiceId . '/credit', $data);
    }

    /**
     * List payments
     */
    public function listPayments(array $params = []): array
    {
        return $this->http->get('/payment', $params);
    }

    /**
     * Get payment fees
     */
    public function getPaymentFees(): array
    {
        return $this->http->get('/payment/fees');
    }

}
