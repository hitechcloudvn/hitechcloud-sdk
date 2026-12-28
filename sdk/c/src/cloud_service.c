#include "hitechcloud/cloud_service.h"
#include <stdlib.h>


/* POST /api/service/{id}/vms/{vmid}/shutdown - Perform graceful shutdown */
char *hc_cloud_service_shutdown_vm(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/shutdown", params, body);
}

/* POST /api/service/{id}/vms/{vmid}/reset - Reset virtual server power */
char *hc_cloud_service_reset_vm(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/reset", params, body);
}

/* POST /api/service/{id}/vms/{vmid}/hostname - Update VM hostname */
char *hc_cloud_service_change_hostname(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: POST service/{id}/vms/{vmid}/hostname (use the Bare Metal update-hostname call (service/{id}/hostname))");
}

/* GET /api/service/{id}/vms/{vmid}/ippool - List IP pools */
char *hc_cloud_service_list_ip_pools(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/vms/{vmid}/ippool", params, body);
}

/* POST /api/service/{id}/vms/{vmid}/ippool/{pool} - Allocate new IP */
char *hc_cloud_service_allocate_ip(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/ippool/{pool}", params, body);
}

/* GET /api/service/{id}/networks - List available networks */
char *hc_cloud_service_list_networks(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/networks", params, body);
}

/* POST /api/service/{id}/vms/{vmid}/interfaces - Add network interface */
char *hc_cloud_service_add_interface(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/vms/{vmid}/interfaces", params, body);
}

/* GET /api/service/{id}/vms/{vmid}/interfaces/{iface} - Get interface details */
char *hc_cloud_service_get_interface(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/vms/{vmid}/interfaces/{iface}", params, body);
}

/* PUT /api/service/{id}/vms/{vmid}/interfaces/{iface} - Update interface */
char *hc_cloud_service_update_interface(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/service/{id}/vms/{vmid}/interfaces/{iface}", params, body);
}

/* DELETE /api/service/{id}/vms/{vmid}/interfaces/{iface} - Remove interface */
char *hc_cloud_service_remove_interface(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "DELETE", "/api/service/{id}/vms/{vmid}/interfaces/{iface}", params, body);
}

