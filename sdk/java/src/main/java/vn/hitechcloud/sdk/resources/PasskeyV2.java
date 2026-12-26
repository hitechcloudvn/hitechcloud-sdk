package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class PasskeyV2 extends BaseResource {

    public PasskeyV2(HttpClient http) {
        super(http);
    }

    /** Get status */
    public Map<String, Object> status(String userType, int userId) throws Exception {
        return http.get(String.format("/passkeyv2/status/%s/%s", userType, userId));
    }

    /** List credentials */
    public Map<String, Object> credentials(String userType, int userId) throws Exception {
        return http.get(String.format("/passkeyv2/credentials/%s/%s", userType, userId));
    }

    /** Delete credential */
    public Map<String, Object> deleteCredential(String userType, int userId, Map<String, Object> data) throws Exception {
        return http.post(String.format("/passkeyv2/credentials/%s/%s/delete", userType, userId), data);
    }

    /** Send email OTP */
    public Map<String, Object> sendEmailOtp(Map<String, Object> data) throws Exception {
        return http.post("/passkeyv2/email_otp/send", data);
    }

    /** Verify email OTP */
    public Map<String, Object> verifyEmailOtp(Map<String, Object> data) throws Exception {
        return http.post("/passkeyv2/email_otp/verify", data);
    }

    /** Disable MFA */
    public Map<String, Object> disableMfa(String userType, int userId) throws Exception {
        return http.post(String.format("/passkeyv2/disable/%s/%s", userType, userId), null);
    }

}
