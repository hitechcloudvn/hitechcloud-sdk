package vn.hitechcloud.sdk.resources;

import java.util.LinkedHashMap;
import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

/** Account Authentication. Prefer HiTechCloudClient.login/logout, which also manage tokens. */
public class Auth extends BaseResource {

    public Auth(HttpClient http) {
        super(http);
    }

    /** POST /login (stores the token pair) */
    public Map<String, Object> login(String email, String password) throws Exception {
        return http.login(email, password, null);
    }

    /** POST /logout */
    public Map<String, Object> logout() throws Exception {
        return http.post("/logout", null);
    }

    /** POST /token using the stored refresh token */
    public Map<String, Object> refreshToken() throws Exception {
        return http.refresh();
    }

    /** POST /revoke */
    public Map<String, Object> revokeToken() throws Exception {
        return http.post("/revoke", null);
    }

    /** POST /passwordreset */
    public Map<String, Object> passwordReset(String email) throws Exception {
        Map<String, Object> body = new LinkedHashMap<>();
        body.put("email", email);
        return http.requestAnonymous("POST", "/passwordreset", body);
    }

    /** POST /signup */
    public Map<String, Object> signup(String email, String password, String firstName, String lastName) throws Exception {
        Map<String, Object> body = new LinkedHashMap<>();
        body.put("email", email);
        body.put("password", password);
        body.put("first_name", firstName);
        body.put("last_name", lastName);
        return http.requestAnonymous("POST", "/signup", body);
    }
}
