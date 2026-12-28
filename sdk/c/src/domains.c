#include "hitechcloud/domains.h"
#include <stdlib.h>


/* GET /api/domain - List domains under your account */
char *hc_domains_list(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain", params, body);
}

/* GET /api/domain/{id} - Get domain details */
char *hc_domains_get(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}", params, body);
}

/* GET /api/domain/name/{name} - Get domain details by name */
char *hc_domains_get_by_name(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/name/{name}", params, body);
}

/* GET /api/whois/{domain} - WHOIS lookup */
char *hc_domains_whois(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/whois/{domain}", params, body);
}

/* GET /api/whoislookup/{domain} - Perform WHOIS lookup */
char *hc_domains_whois_lookup(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/whoislookup/{domain}", params, body);
}

/* POST /api/domain/lookup (pass name) - Check domain availability */
char *hc_domains_check_availability(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/domain/lookup", params, body);
}

/* GET /api/domain/{id}/ns - Get domain nameservers */
char *hc_domains_get_nameservers(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/ns", params, body);
}

/* PUT /api/domain/{id}/ns - Update domain nameservers */
char *hc_domains_update_nameservers(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/domain/{id}/ns", params, body);
}

/* GET /api/domain/{id}/epp - Get domain EPP code */
char *hc_domains_get_epp_code(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/epp", params, body);
}

/* POST /api/domain/{id}/sync - Synchronize domain */
char *hc_domains_sync(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/domain/{id}/sync", params, body);
}

/* GET /api/domain/{id}/reglock - Get domain lock status */
char *hc_domains_get_lock(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/reglock", params, body);
}

/* PUT /api/domain/{id}/reglock - Update domain lock */
char *hc_domains_update_lock(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/domain/{id}/reglock", params, body);
}

/* PUT /api/domain/{id}/idprotection - Update ID protection */
char *hc_domains_update_id_protection(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/domain/{id}/idprotection", params, body);
}

/* GET /api/domain/{id}/contact - Get domain contact info */
char *hc_domains_get_contact(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/contact", params, body);
}

/* PUT /api/domain/{id}/contact - Update domain contact info */
char *hc_domains_update_contact(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/domain/{id}/contact", params, body);
}

/* GET /api/domain/{id}/emforwarding - Get email forwarding */
char *hc_domains_get_email_forwarding(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/emforwarding", params, body);
}

/* PUT /api/domain/{id}/emforwarding - Update email forwarding */
char *hc_domains_update_email_forwarding(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/domain/{id}/emforwarding", params, body);
}

/* GET /api/domain/order - List available TLDs */
char *hc_domains_get_available_tlds(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/order", params, body);
}

/* POST /api/domain/order - Order new domain */
char *hc_domains_order(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/domain/order", params, body);
}

/* POST /api/domain/{id}/renew - Renew domain */
char *hc_domains_renew(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/domain/{id}/renew", params, body);
}

/* GET /api/domain/order/{id}/form - Get additional data for TLD */
char *hc_domains_get_tld_form(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/order/{id}/form", params, body);
}

/* GET /api/domain/{id}/documents - Get domain documents */
char *hc_domains_get_documents(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/documents", params, body);
}

