#include "hitechcloud/url_shortener.h"
#include <stdlib.h>


/* POST /api/url-shortener/shorten - Shorten a URL */
char *hc_url_shortener_shorten(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/url-shortener/shorten", params, body);
}

/* GET /api/url-shortener/links - List links */
char *hc_url_shortener_list_links(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/url-shortener/links", params, body);
}

/* GET /api/url-shortener/config - Get shortener config */
char *hc_url_shortener_get_config(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/url-shortener/config", params, body);
}

/* GET /api/url-shortener/stats - Get link stats */
char *hc_url_shortener_get_stats(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/url-shortener/stats", params, body);
}

/* GET /api/url-shortener/links/{id} - Get link details */
char *hc_url_shortener_get_link(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/url-shortener/links/{id}", params, body);
}

/* DELETE /api/url-shortener/links/{id} - Delete link */
char *hc_url_shortener_delete_link(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "DELETE", "/api/url-shortener/links/{id}", params, body);
}

