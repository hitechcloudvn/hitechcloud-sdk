package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class EmailMfaV2 extends BaseResource {

    public EmailMfaV2(HttpClient http) {
        super(http);
    }

    /** Get status */
    public Map<String, Object> status(String userType, int userId) throws Exception {
        return http.get(String.format("/email_mfa_v2/status/%s/%s", userType, userId));
    }

    /** Send OTP */
    public Map<String, Object> send(Map<String, Object> data) throws Exception {
        return http.post("/email_mfa_v2/send", data);
    }

    /** Verify OTP */
    public Map<String, Object> verify(Map<String, Object> data) throws Exception {
        return http.post("/email_mfa_v2/verify", data);
    }

    /** List sessions */
    public Map<String, Object> list(String userType, int userId) throws Exception {
        return http.get(String.format("/email_mfa_v2/list/%s/%s", userType, userId));
    }

    /** Revoke all */
    public Map<String, Object> revokeAll(Map<String, Object> data) throws Exception {
        return http.post("/email_mfa_v2/revokeall", data);
    }

    /** Disable MFA */
    public Map<String, Object> disable(Map<String, Object> data) throws Exception {
        return http.post("/email_mfa_v2/disable", data);
    }

}
