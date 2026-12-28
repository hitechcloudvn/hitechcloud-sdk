#include "hitechcloud/vcloudstack.h"
#include <stdlib.h>


/* POST /api/service/{id}/vms/{vmid}/rescue - Reboot VM into rescue mode */
char *hc_vcloudstack_rescue_vm(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/rescue", params, body);
}

/* POST /api/service/{id}/vms/{vmid}/unrescue - Disable rescue mode */
char *hc_vcloudstack_unrescue_vm(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/unrescue", params, body);
}

/* GET /api/service/{id}/vms/{vmid}/console - Get VM console */
char *hc_vcloudstack_get_console(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/vms/{vmid}/console", params, body);
}

/* GET /api/service/{id}/vms/{vmid}/usage - Get VM usage details */
char *hc_vcloudstack_get_usage(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/vms/{vmid}/usage", params, body);
}

