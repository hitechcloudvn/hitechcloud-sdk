#include "hitechcloud/will_expired.h"
#include <stdlib.h>


/* GET /api/willexpired - List expiring services and domains */
char *hc_will_expired_list_expiring(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired", params, body);
}

/* GET /api/willexpired/summary - Expiring summary */
char *hc_will_expired_get_summary(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired/summary", params, body);
}

/* GET /api/willexpired/config - Module configuration */
char *hc_will_expired_get_config(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired/config", params, body);
}

/* GET /api/willexpired/invoices - Open renewal invoices */
char *hc_will_expired_list_open_invoices(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired/invoices", params, body);
}

/* GET /api/willexpired/requests - Renewal request log */
char *hc_will_expired_list_requests(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired/requests", params, body);
}

/* GET /api/willexpired/export - Export all expiring items */
char *hc_will_expired_export_all(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired/export", params, body);
}

/* GET /api/willexpired/{type}/{id} - Get item detail */
char *hc_will_expired_get_item(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired/{type}/{id}", params, body);
}

/* POST /api/willexpired/{type}/{id}/renew - Renew item */
char *hc_will_expired_renew(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/willexpired/{type}/{id}/renew", params, body);
}

/* GET /api/willexpired/{type}/{id}/autorenew - Get auto-renew status */
char *hc_will_expired_get_autorenew(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/willexpired/{type}/{id}/autorenew", params, body);
}

/* PUT /api/willexpired/{type}/{id}/autorenew - Set auto-renew */
char *hc_will_expired_set_autorenew(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/willexpired/{type}/{id}/autorenew", params, body);
}

