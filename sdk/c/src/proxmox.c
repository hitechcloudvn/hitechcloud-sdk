#include "hitechcloud/proxmox.h"
#include <stdlib.h>


/* GET /api/service/{id}/htcpve/status - Get machine status */
char *hc_proxmox_get_status(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcpve/status", params, body);
}

/* POST /api/service/{id}/htcpve/power - Power action (start/stop/shutdown/reboot/reset) */
char *hc_proxmox_power_action(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/htcpve/power", params, body);
}

/* GET /api/service/{id}/htcpve/vms - List machines */
char *hc_proxmox_list_vms(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcpve/vms", params, body);
}

/* GET /api/service/{id}/htcpve/ips - List addresses */
char *hc_proxmox_list_ips(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcpve/ips", params, body);
}

/* POST /api/service/{id}/htcpve/rdns - Set reverse DNS */
char *hc_proxmox_set_rdns(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/htcpve/rdns", params, body);
}

/* GET /api/service/{id}/htcpve/backups - List backups */
char *hc_proxmox_list_backups(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcpve/backups", params, body);
}

/* POST /api/service/{id}/htcpve/backups - Create backup */
char *hc_proxmox_create_backup(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/htcpve/backups", params, body);
}

/* GET /api/service/{id}/htcpve/snapshots - List snapshots */
char *hc_proxmox_list_snapshots(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcpve/snapshots", params, body);
}

/* POST /api/service/{id}/htcpve/snapshots - Create snapshot */
char *hc_proxmox_create_snapshot(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/htcpve/snapshots", params, body);
}

/* GET /api/service/{id}/htcpve/usage - Get bandwidth usage */
char *hc_proxmox_get_bandwidth_usage(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/htcpve/usage", params, body);
}

