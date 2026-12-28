#include "hitechcloud/ssl.h"
#include <stdlib.h>


/* GET /api/certificate - List all SSL certificates */
char *hc_ssl_list(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/certificate", params, body);
}

/* GET /api/certificate/{id} - Return certificate details */
char *hc_ssl_get(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/certificate/{id}", params, body);
}

/* GET /api/certificate/{id}/crt - Download X.509 certificate */
char *hc_ssl_download(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/certificate/{id}/crt", params, body);
}

/* GET /api/certificate/order - List available certificates for purchase */
char *hc_ssl_list_available(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/certificate/order", params, body);
}

/* POST /api/certificate/order - Order new certificate */
char *hc_ssl_order(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/certificate/order", params, body);
}

/* GET /api/certificate/order/{product_id}/software - List server software */
char *hc_ssl_list_server_software(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/certificate/order/{product_id}/software", params, body);
}

