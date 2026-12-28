#include "hitechcloud/partner.h"
#include <stdlib.h>


/* GET /api/partner - Get partner info */
char *hc_partner_get_partner_info(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner", params, body);
}

/* POST /api/partner/apply - Apply to partner program */
char *hc_partner_apply(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/partner/apply", params, body);
}

/* GET /api/partner/tiers - List partner tiers */
char *hc_partner_list_tiers(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/tiers", params, body);
}

/* GET /api/partner/pricing - Get partner pricing */
char *hc_partner_get_pricing(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/pricing", params, body);
}

/* GET /api/partner/customers - List customers */
char *hc_partner_list_customers(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/customers", params, body);
}

/* GET /api/partner/earnings - Get earnings */
char *hc_partner_get_earnings(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/earnings", params, body);
}

/* GET /api/partner/wallet - Get wallet balance */
char *hc_partner_get_wallet(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/wallet", params, body);
}

/* GET /api/partner/payouts - List payouts */
char *hc_partner_list_payouts(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/payouts", params, body);
}

/* POST /api/partner/payouts - Request payout */
char *hc_partner_request_payout(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/partner/payouts", params, body);
}

/* GET /api/partner/leads - List leads */
char *hc_partner_list_leads(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/leads", params, body);
}

/* POST /api/partner/leads - Create lead */
char *hc_partner_create_lead(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/partner/leads", params, body);
}

/* GET /api/partner/referral - Get referral info */
char *hc_partner_get_referral(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/referral", params, body);
}

/* GET /api/partner/rates - Get exchange rates */
char *hc_partner_get_rates(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/partner/rates", params, body);
}

