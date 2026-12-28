#include "hitechcloud/proxmox_backup.h"
#include <stdlib.h>


/* GET /api/service/{id}/pbs - Get backup connection info */
char *hc_proxmox_backup_get_connection_info(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: GET service/{id}/pbs (use the client area)");
}

/* GET /api/service/{id}/pbs/credentials - Get backup credentials */
char *hc_proxmox_backup_get_credentials(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: GET service/{id}/pbs/credentials (use the client area)");
}

/* GET /api/service/{id}/pbs/usage - Get backup usage */
char *hc_proxmox_backup_get_usage(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: GET service/{id}/pbs/usage (use the client area)");
}

/* GET /api/service/{id}/pbs/metrics - Get backup metrics */
char *hc_proxmox_backup_get_metrics(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: GET service/{id}/pbs/metrics (use the client area)");
}

/* GET /api/service/{id}/pbs/snapshots - List snapshots */
char *hc_proxmox_backup_list_snapshots(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: GET service/{id}/pbs/snapshots (use the client area)");
}

/* GET /api/service/{id}/pbs/groups - List backup groups */
char *hc_proxmox_backup_list_groups(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: GET service/{id}/pbs/groups (use the client area)");
}

/* POST /api/service/{id}/pbs/password - Change backup password */
char *hc_proxmox_backup_change_password(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: POST service/{id}/pbs/password (use the client area)");
}

/* POST /api/service/{id}/pbs/token - Rotate API token */
char *hc_proxmox_backup_rotate_token(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: POST service/{id}/pbs/token (use the client area)");
}

/* DELETE /api/service/{id}/pbs/token - Revoke API token */
char *hc_proxmox_backup_revoke_token(hc_http_client_t *client, const char *params, const char *body) {
    return hc_unavailable(client, "not available in the HiTechCloud User API: DELETE service/{id}/pbs/token (use the client area)");
}

