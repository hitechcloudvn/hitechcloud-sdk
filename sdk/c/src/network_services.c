#include "hitechcloud/network_services.h"
#include <stdlib.h>


/* GET /api/service/{id}/ip - List Service IP Addresses */
char *hc_network_services_list_ips(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/ip", params, body);
}

/* GET /api/service/{id}/rdns - Get reverse DNS entries */
char *hc_network_services_get_rdns(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/rdns", params, body);
}

/* POST /api/service/{id}/rdns - Update reverse DNS entries */
char *hc_network_services_update_rdns(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/rdns", params, body);
}

