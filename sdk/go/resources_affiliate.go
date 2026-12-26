package hitechcloud

// AffiliateResource handles Affiliate endpoints
type AffiliateResource struct {
	client *HTTPClient
}

// GetSummary - Get affiliate summary
func (r *AffiliateResource) GetSummary() (map[string]interface{}, error) {
	return r.client.Get("/affiliates/summary", nil)
}

// ListCampaigns - List campaigns
func (r *AffiliateResource) ListCampaigns() (map[string]interface{}, error) {
	return r.client.Get("/affiliates/campaigns", nil)
}

// ListCommissions - List commissions
func (r *AffiliateResource) ListCommissions(params map[string]string) (map[string]interface{}, error) {
	return r.client.Get("/affiliates/commissions", params)
}

// ListPayouts - List payouts
func (r *AffiliateResource) ListPayouts() (map[string]interface{}, error) {
	return r.client.Get("/affiliates/payouts", nil)
}

// ListVouchers - List vouchers
func (r *AffiliateResource) ListVouchers() (map[string]interface{}, error) {
	return r.client.Get("/affiliates/vouchers", nil)
}

// ListCommissionPlans - List commission plans
func (r *AffiliateResource) ListCommissionPlans() (map[string]interface{}, error) {
	return r.client.Get("/affiliates/commissionplans", nil)
}
