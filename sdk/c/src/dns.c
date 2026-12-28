#include "hitechcloud/dns.h"
#include <stdlib.h>


/* GET /api/dns - List all DNS zones */
char *hc_dns_list(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/dns", params, body);
}

/* GET /api/service/{service_id}/dns - List DNS zones for service */
char *hc_dns_list_for_service(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{service_id}/dns", params, body);
}

/* POST /api/service/{service_id}/dns - Create DNS zone */
char *hc_dns_add_zone(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{service_id}/dns", params, body);
}

/* GET /api/service/{service_id}/dns/{zone_id} - Get DNS zone details */
char *hc_dns_get_zone(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{service_id}/dns/{zone_id}", params, body);
}

/* DELETE /api/service/{service_id}/dns/{zone_id} - Remove DNS zone */
char *hc_dns_delete_zone(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "DELETE", "/api/service/{service_id}/dns/{zone_id}", params, body);
}

/* POST /api/service/{service_id}/dns/{zone_id}/records - Add DNS record */
char *hc_dns_add_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{service_id}/dns/{zone_id}/records", params, body);
}

/* PUT /api/service/{service_id}/dns/{zone_id}/records/{record_id} - Edit DNS record */
char *hc_dns_edit_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/service/{service_id}/dns/{zone_id}/records/{record_id}", params, body);
}

/* DELETE /api/service/{service_id}/dns/{zone_id}/records/{record_id} - Remove DNS record */
char *hc_dns_delete_record(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "DELETE", "/api/service/{service_id}/dns/{zone_id}/records/{record_id}", params, body);
}

