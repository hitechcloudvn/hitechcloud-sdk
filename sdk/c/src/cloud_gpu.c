#include "hitechcloud/cloud_gpu.h"
#include <stdlib.h>


/* PUT /api/service/{id}/vms/reboot - Reboot virtual server */
char *hc_cloud_gpu_reboot(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/service/{id}/vms/reboot", params, body);
}

/* PUT /api/service/{id}/vms/stop - Stop virtual server */
char *hc_cloud_gpu_stop(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/service/{id}/vms/stop", params, body);
}

/* PUT /api/service/{id}/vms/start - Start virtual server */
char *hc_cloud_gpu_start(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/service/{id}/vms/start", params, body);
}

/* GET /api/service/{id}/vms/firewall - Get firewall rules */
char *hc_cloud_gpu_get_firewall_rules(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/vms/firewall", params, body);
}

/* POST /api/service/{id}/vms/firewall - Add firewall rules */
char *hc_cloud_gpu_add_firewall_rules(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/firewall", params, body);
}

/* DELETE /api/service/{id}/vms/firewall/{position} - Remove firewall rule */
char *hc_cloud_gpu_remove_firewall_rule(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "DELETE", "/api/service/{id}/vms/firewall/{position}", params, body);
}

