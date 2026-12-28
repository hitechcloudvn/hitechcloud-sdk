#include "hitechcloud/hosting.h"
#include <stdlib.h>


/* GET /api/service/{id}/reinstall - Return installation options */
char *hc_hosting_get_reinstall_details(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/reinstall", params, body);
}

/* POST /api/service/{id}/reinstall - Reinstall server */
char *hc_hosting_reinstall(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/reinstall", params, body);
}

/* GET /api/service/{id}/status - Return server power status */
char *hc_hosting_get_status(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/status", params, body);
}

/* GET /api/service/{id}/bandwidth - Return bandwidth usage graphs */
char *hc_hosting_get_bandwidth_graphs(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/bandwidth", params, body);
}

/* GET /api/service/{id}/bandwidth - Return bandwidth usage and billing */
char *hc_hosting_get_bandwidth_usage(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/bandwidth", params, body);
}

/* POST /api/service/{id}/reset - Reset server */
char *hc_hosting_reset(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/reset", params, body);
}

