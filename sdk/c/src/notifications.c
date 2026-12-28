#include "hitechcloud/notifications.h"
#include <stdlib.h>


/* GET /api/notifications - List all notifications */
char *hc_notifications_list(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/notifications", params, body);
}

/* GET /api/notifications/new - Return only new portal notifications */
char *hc_notifications_list_new(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/notifications/new", params, body);
}

/* PUT /api/notifications/{id}/ack - Mark notification as read */
char *hc_notifications_acknowledge(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/notifications/{id}/ack", params, body);
}

