#include "hitechcloud/auth.h"
#include <stdlib.h>


/* POST /api/login - Authenticate and obtain access token */
char *hc_auth_login(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/login", params, body);
}

/* POST /api/logout - Invalidate current access token */
char *hc_auth_logout(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/logout", params, body);
}

/* POST /api/token - Generate new token using refresh token */
char *hc_auth_refresh_token(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/token", params, body);
}

/* POST /api/revoke - Invalidate authorization and refresh token */
char *hc_auth_revoke_token(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/revoke", params, body);
}

/* POST /api/passwordreset - Request password reset email */
char *hc_auth_password_reset(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/passwordreset", params, body);
}

/* POST /api/signup - Create new account */
char *hc_auth_signup(hc_http_client_t *client, const char *params, const char *body) {
    return hc_request(client, "POST", "/api/signup", params, body);
}

