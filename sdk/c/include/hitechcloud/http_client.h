#ifndef HITECHCLOUD_HTTP_CLIENT_H
#define HITECHCLOUD_HTTP_CLIENT_H

#include <curl/curl.h>

#define HC_SDK_VERSION "2.3.0"
/* Base URLs. v1 paths already start with /api. */
#define HC_BASE_URL_PRODUCTION "https://api.hitechcloud.vn"
#define HC_BASE_URL_OTE "https://ote.hitechcloud.vn"

typedef struct {
    char *base_url;
    char *token;
    long timeout;
    int max_retries;
    CURL *curl;
    char last_error[512];
} hc_http_client_t;

hc_http_client_t *hc_http_client_new(const char *base_url, const char *token, long timeout, int max_retries);
void hc_http_client_free(hc_http_client_t *client);
char *hc_http_get(hc_http_client_t *client, const char *path, const char *params);
char *hc_http_post(hc_http_client_t *client, const char *path, const char *body);
char *hc_http_put(hc_http_client_t *client, const char *path, const char *body);
char *hc_http_delete(hc_http_client_t *client, const char *path);

/*
 * Generic request used by every resource function.
 * path_template may contain {name} placeholders; they are filled from params, a query string such as
 * "id=123&vmid=7&page=1" (values must already be URL-encoded). Keys used by placeholders are removed,
 * the rest is sent as the query string. body is the JSON body for POST/PUT (NULL for none).
 * Returns the response body (caller frees) or NULL on a client-side error; see hc_http_last_error().
 */
char *hc_request(hc_http_client_t *client, const char *method, const char *path_template, const char *params, const char *body);
/* Always returns NULL and records "not available in the HiTechCloud User API: ..." as the last error. */
char *hc_unavailable(hc_http_client_t *client, const char *message);
/* Last client-side error message, or "" when the last call did not fail on the client side. */
const char *hc_http_last_error(hc_http_client_t *client);

#endif
