#include "hitechcloud/support.h"
#include <stdlib.h>


/* GET /api/tickets - List support tickets */
char *hc_support_list_tickets(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/tickets", params, body);
}

/* POST /api/tickets - Create new support ticket */
char *hc_support_create_ticket(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/tickets", params, body);
}

/* GET /api/tickets/{number} - Get ticket details with replies */
char *hc_support_get_ticket(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/tickets/{number}", params, body);
}

/* POST /api/tickets/{number} - Reply to ticket */
char *hc_support_reply(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/tickets/{number}", params, body);
}

/* GET /api/ticket/attachment/{file} - Get ticket attachment */
char *hc_support_get_attachment(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/ticket/attachment/{file}", params, body);
}

/* PUT /api/tickets/{number}/open - Re-open closed ticket */
char *hc_support_reopen(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/tickets/{number}/open", params, body);
}

/* PUT /api/tickets/{number}/close - Close ticket */
char *hc_support_close(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "PUT", "/api/tickets/{number}/close", params, body);
}

/* GET /api/ticket/departments - List ticket departments */
char *hc_support_list_departments(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/ticket/departments", params, body);
}

/* GET /api/news - List news */
char *hc_support_list_news(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/news", params, body);
}

/* GET /api/news/{news_id} - Get news item details */
char *hc_support_get_news(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/news/{news_id}", params, body);
}

/* GET /api/knowledgebase - List knowledgebase categories */
char *hc_support_list_knowledgebase_categories(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/knowledgebase", params, body);
}

/* GET /api/knowledgebase/{category_id} - Get category with articles */
char *hc_support_get_knowledgebase_category(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/knowledgebase/{category_id}", params, body);
}

/* GET /api/knowledgebase/article/{article_id} - Get article details */
char *hc_support_get_knowledgebase_article(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "GET", "/api/knowledgebase/article/{article_id}", params, body);
}

