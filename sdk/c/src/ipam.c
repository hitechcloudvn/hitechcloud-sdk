#include "hitechcloud/ipam.h"
#include <stdlib.h>


/* GET /api/service/{id}/htcipam/ips - List IP addresses */
char *hc_ipam_list_ips(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcipam/ips", params, body);
}

/* GET /api/service/{id}/htcipam/subnets - List subnets */
char *hc_ipam_list_subnets(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcipam/subnets", params, body);
}

/* GET /api/service/{id}/htcipam/rdns - List reverse DNS records */
char *hc_ipam_list_rdns(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcipam/rdns", params, body);
}

/* POST /api/service/{id}/htcipam/rdns - Set reverse DNS */
char *hc_ipam_set_rdns(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/htcipam/rdns", params, body);
}

