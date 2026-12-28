#include "hitechcloud/contacts.h"
#include <stdlib.h>


/* GET /api/contact - Return a list of contacts on this account */
char *hc_contacts_list(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/contact", params, body);
}

/* POST /api/contact - Create new contact account */
char *hc_contacts_create(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/contact", params, body);
}

/* GET /api/contact/privileges - List possible contact privileges */
char *hc_contacts_get_privileges(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/contact/privileges", params, body);
}

/* GET /api/contact/{id} - Get contact details */
char *hc_contacts_get(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/contact/{id}", params, body);
}

/* PUT /api/contact/{id} - Update contact details */
char *hc_contacts_update(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/contact/{id}", params, body);
}

