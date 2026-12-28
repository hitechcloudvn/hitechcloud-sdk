#include "hitechcloud/virtualizor.h"
#include <stdlib.h>


/* POST /api/service/{id}/vms/{vmid}/suspend - Suspend virtual server */
char *hc_virtualizor_suspend(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/suspend", params, body);
}

/* POST /api/service/{id}/vms/{vmid}/unsuspend - Unsuspend virtual server */
char *hc_virtualizor_unsuspend(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/unsuspend", params, body);
}

/* GET /api/service/{id}/vms/{vmid}/rebuild - List rebuild templates */
char *hc_virtualizor_list_rebuild_templates(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/vms/{vmid}/rebuild", params, body);
}

/* POST /api/service/{id}/vms/{vmid}/addsshkey - Change SSH key */
char *hc_virtualizor_change_ssh_key(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/addsshkey", params, body);
}

