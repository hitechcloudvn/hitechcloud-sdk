#include "hitechcloud/collocation.h"
#include <stdlib.h>


/* GET /api/service/{id}/pdu - List PDU ports assigned to service */
char *hc_collocation_list_pdu_ports(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/pdu", params, body);
}

/* GET /api/service/{id}/pdu/{port} - Get PDU port/outlet state */
char *hc_collocation_get_pdu_port_state(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/service/{id}/pdu/{port}", params, body);
}

/* POST /api/service/{id}/pdu/{port} - Set PDU port/outlet state */
char *hc_collocation_set_pdu_port_status(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/service/{id}/pdu/{port}", params, body);
}

