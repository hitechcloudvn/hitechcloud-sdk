#include "hitechcloud/location_v2.h"
#include <stdlib.h>


/* GET /api/location_v2/countries - Return list of countries */
char *hc_location_v2_list_countries(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/location_v2/countries", params, body);
}

/* GET /api/location_v2/{code}/state - Return states for a country code */
char *hc_location_v2_get_states(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/location_v2/{code}/state", params, body);
}

/* GET /api/location_v2/state/{id}/city - Return cities for a state ID */
char *hc_location_v2_get_cities(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/location_v2/state/{id}/city", params, body);
}

/* GET /api/location_v2/state/city/{name} - Return cities for a state name */
char *hc_location_v2_get_cities_by_state_name(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/location_v2/state/city/{name}", params, body);
}

