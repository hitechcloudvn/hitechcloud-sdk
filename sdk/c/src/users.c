#include "hitechcloud/users.h"
#include <stdlib.h>


/* GET /api/details - Return registration details for my account */
char *hc_users_get_details(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/details", params, body);
}

/* PUT /api/details - Update registration details */
char *hc_users_update_details(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/details", params, body);
}

/* GET /api/logs - Returns logs from history */
char *hc_users_get_logs(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/logs", params, body);
}

