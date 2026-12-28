#include "hitechcloud/http_client.h"
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <strings.h>

typedef struct { char *data; size_t size; } response_t;

static size_t write_callback(void *contents, size_t size, size_t nmemb, void *userp) {
    size_t total = size * nmemb;
    response_t *resp = (response_t *)userp;
    char *ptr = realloc(resp->data, resp->size + total + 1);
    if (!ptr) return 0;
    resp->data = ptr;
    memcpy(&(resp->data[resp->size]), contents, total);
    resp->size += total;
    resp->data[resp->size] = '\0';
    return total;
}

hc_http_client_t *hc_http_client_new(const char *base_url, const char *token, long timeout, int max_retries) {
    hc_http_client_t *c = calloc(1, sizeof(hc_http_client_t));
    if (!c) return NULL;
    c->base_url = strdup(base_url);
    c->token = token ? strdup(token) : NULL;
    c->timeout = timeout;
    c->max_retries = max_retries;
    c->curl = curl_easy_init();
    return c;
}

void hc_http_client_free(hc_http_client_t *c) {
    if (!c) return;
    free(c->base_url);
    free(c->token);
    curl_easy_cleanup(c->curl);
    free(c);
}

static char *build_url(const char *base, const char *path, const char *params) {
    size_t len = strlen(base) + strlen(path) + (params ? strlen(params) : 0) + 3;
    char *url = malloc(len);
    snprintf(url, len, "%s%s%s%s", base, path, params ? "?" : "", params ? params : "");
    return url;
}

static struct curl_slist *make_headers(hc_http_client_t *c) {
    struct curl_slist *h = NULL;
    h = curl_slist_append(h, "Content-Type: application/json");
    h = curl_slist_append(h, "Accept: application/json");
    if (c->token) { char auth_hdr[512]; snprintf(auth_hdr, sizeof(auth_hdr), "Authorization: Bearer %s", c->token); h = curl_slist_append(h, auth_hdr); }
    return h;
}

static response_t do_request(hc_http_client_t *c, const char *url, const char *method, const char *body) {
    response_t resp = {.data = malloc(1), .size = 0};
    curl_easy_reset(c->curl);
    curl_easy_setopt(c->curl, CURLOPT_URL, url);
    curl_easy_setopt(c->curl, CURLOPT_WRITEFUNCTION, write_callback);
    curl_easy_setopt(c->curl, CURLOPT_WRITEDATA, &resp);
    curl_easy_setopt(c->curl, CURLOPT_TIMEOUT, c->timeout);
    struct curl_slist *h = make_headers(c);
    curl_easy_setopt(c->curl, CURLOPT_HTTPHEADER, h);
    if (strcmp(method, "POST") == 0) {
        curl_easy_setopt(c->curl, CURLOPT_POST, 1L);
        if (body) curl_easy_setopt(c->curl, CURLOPT_POSTFIELDS, body);
    } else if (strcmp(method, "PUT") == 0) {
        curl_easy_setopt(c->curl, CURLOPT_CUSTOMREQUEST, "PUT");
        if (body) curl_easy_setopt(c->curl, CURLOPT_POSTFIELDS, body);
    } else if (strcmp(method, "DELETE") == 0) {
        curl_easy_setopt(c->curl, CURLOPT_CUSTOMREQUEST, "DELETE");
    }
    curl_easy_perform(c->curl);
    curl_slist_free_all(h);
    return resp;
}

char *hc_http_get(hc_http_client_t *c, const char *path, const char *params) {
    char *url = build_url(c->base_url, path, params);
    response_t r = do_request(c, url, "GET", NULL);
    free(url); return r.data;
}

char *hc_http_post(hc_http_client_t *c, const char *path, const char *body) {
    char *url = build_url(c->base_url, path, NULL);
    response_t r = do_request(c, url, "POST", body);
    free(url); return r.data;
}

char *hc_http_put(hc_http_client_t *c, const char *path, const char *body) {
    char *url = build_url(c->base_url, path, NULL);
    response_t r = do_request(c, url, "PUT", body);
    free(url); return r.data;
}

char *hc_http_delete(hc_http_client_t *c, const char *path) {
    char *url = build_url(c->base_url, path, NULL);
    response_t r = do_request(c, url, "DELETE", NULL);
    free(url); return r.data;
}

/* ---- placeholder substitution ------------------------------------------------------------- */

static void set_error(hc_http_client_t *c, const char *msg) {
    snprintf(c->last_error, sizeof(c->last_error), "%s", msg);
}

const char *hc_http_last_error(hc_http_client_t *c) { return c ? c->last_error : ""; }

char *hc_unavailable(hc_http_client_t *c, const char *message) {
    if (c) set_error(c, message);
    return NULL;
}

/* value of key in "a=1&b=2" (malloc'd) or NULL */
static char *param_value(const char *params, const char *key, size_t klen) {
    if (!params) return NULL;
    const char *p = params;
    while (*p) {
        const char *end = strchr(p, '&');
        size_t len = end ? (size_t)(end - p) : strlen(p);
        if (len > klen && strncmp(p, key, klen) == 0 && p[klen] == '=') {
            size_t vlen = len - klen - 1;
            char *v = malloc(vlen + 1);
            memcpy(v, p + klen + 1, vlen); v[vlen] = '\0';
            return v;
        }
        if (!end) break;
        p = end + 1;
    }
    return NULL;
}

/* power action aliases: on/start -> poweron, off/stop/shutdown -> poweroff, restart/reset -> reboot */
static const char *normalise_action(const char *a) {
    static const char *map[][2] = {{"poweron","poweron"},{"on","poweron"},{"start","poweron"},
        {"poweroff","poweroff"},{"off","poweroff"},{"stop","poweroff"},{"shutdown","poweroff"},
        {"reboot","reboot"},{"restart","reboot"},{"reset","reboot"}};
    for (size_t i = 0; i < sizeof(map) / sizeof(map[0]); i++)
        if (strcasecmp(a, map[i][0]) == 0) return map[i][1];
    return NULL;
}

char *hc_request(hc_http_client_t *c, const char *method, const char *tpl, const char *params, const char *body) {
    if (!c) return NULL;
    c->last_error[0] = '\0';
    size_t cap = strlen(tpl) + (params ? strlen(params) : 0) + 1;
    char *path = calloc(1, cap);
    char used[512] = "&";
    const char *s = tpl;
    while (*s) {
        if (*s == '{') {
            const char *e = strchr(s, '}');
            if (!e) break;
            size_t klen = (size_t)(e - s - 1);
            char *v = param_value(params, s + 1, klen);
            if (!v || !*v) {
                char msg[256];
                snprintf(msg, sizeof(msg), "missing path parameter '%.*s' for %s %s", (int)klen, s + 1, method, tpl);
                set_error(c, msg); free(v); free(path); return NULL;
            }
            const char *val = v;
            if (klen == 6 && strncmp(s + 1, "action", 6) == 0) {
                val = normalise_action(v);
                if (!val) {
                    char msg[256];
                    snprintf(msg, sizeof(msg), "unsupported power action '%s' (use poweron, poweroff or reboot)", v);
                    set_error(c, msg); free(v); free(path); return NULL;
                }
            }
            strcat(path, val);
            free(v);
            if (strlen(used) + klen + 2 < sizeof(used)) { strncat(used, s + 1, klen); strcat(used, "&"); }
            s = e + 1;
        } else {
            size_t l = strlen(path); path[l] = *s; path[l + 1] = '\0'; s++;
        }
    }
    /* remaining query parameters */
    char *query = calloc(1, (params ? strlen(params) : 0) + 1);
    if (params) {
        const char *p = params;
        while (*p) {
            const char *end = strchr(p, '&');
            size_t len = end ? (size_t)(end - p) : strlen(p);
            const char *eq = memchr(p, '=', len);
            size_t klen = eq ? (size_t)(eq - p) : len;
            char key[256];
            snprintf(key, sizeof(key), "&%.*s&", (int)klen, p);
            if (len && !strstr(used, key)) {
                if (*query) strcat(query, "&");
                strncat(query, p, len);
            }
            if (!end) break;
            p = end + 1;
        }
    }
    char *url = build_url(c->base_url, path, *query ? query : NULL);
    response_t r = do_request(c, url, method, body);
    free(url); free(path); free(query);
    return r.data;
}
