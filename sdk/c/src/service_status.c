#include "hitechcloud/service_status.h"
#include <stdlib.h>


/* GET /api/statuses - Returns a list of all statuses */
char *hc_service_status_list(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/statuses", params, body);
}

/* PUT /api/statuses/{id} - Returns details of status */
char *hc_service_status_get(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/statuses/{id}", params, body);
}

