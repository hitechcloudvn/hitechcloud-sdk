#include "hitechcloud/dns_manage.h"
#include <stdlib.h>


/* GET /api/domain/{id}/dns - List DNS records */
char *hc_dns_manage_get_records(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/dns", params, body);
}

/* POST /api/domain/{id}/dns - Create DNS record */
char *hc_dns_manage_create_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/domain/{id}/dns", params, body);
}

/* PUT /api/domain/{id}/dns/{index} - Update DNS record */
char *hc_dns_manage_update_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/domain/{id}/dns/{index}", params, body);
}

/* DELETE /api/domain/{id}/dns/{index} - Remove DNS record */
char *hc_dns_manage_delete_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "DELETE", "/api/domain/{id}/dns/{index}", params, body);
}

/* GET /api/domain/{id}/dns/types - List supported record types */
char *hc_dns_manage_get_record_types(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/dns/types", params, body);
}

/* GET /api/domain/{id}/dnssec/flags - Get available DNSSEC flags */
char *hc_dns_manage_get_dnssec_flags(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/dnssec/flags", params, body);
}

/* GET /api/domain/{id}/dnssec - Get DNSSEC records */
char *hc_dns_manage_get_dnssec_records(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/domain/{id}/dnssec", params, body);
}

/* PUT /api/domain/{id}/dnssec - Create DNSSEC record */
char *hc_dns_manage_create_dnssec_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/domain/{id}/dnssec", params, body);
}

/* DELETE /api/domain/{id}/dnssec/{key} - Remove DNSSEC record */
char *hc_dns_manage_delete_dnssec_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "DELETE", "/api/domain/{id}/dnssec/{key}", params, body);
}

/* POST /api/domain/{id}/reg - Register domain nameserver */
char *hc_dns_manage_register_nameserver(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/domain/{id}/reg", params, body);
}

