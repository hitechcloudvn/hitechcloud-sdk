#include "hitechcloud/cart.h"
#include <stdlib.h>


/* GET /api/category - Return a list of product categories */
char *hc_cart_list_categories(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/category", params, body);
}

/* GET /api/category/{category_id}/product - List products in category */
char *hc_cart_list_products(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/category/{category_id}/product", params, body);
}

/* GET /api/order/{product_id} - Get product configuration details */
char *hc_cart_get_product_config(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/order/{product_id}", params, body);
}

/* POST /api/order/{product_id} - Order new service */
char *hc_cart_order_product(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/order/{product_id}", params, body);
}

/* POST /api/order - Order multiple services */
char *hc_cart_order_multiple(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/order", params, body);
}

/* POST /api/quote - Calculate order cost and recurring prices */
char *hc_cart_get_quote(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/quote", params, body);
}

