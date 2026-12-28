package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class PasskeyV2 extends BaseResource {

    public PasskeyV2(HttpClient http) {
        super(http);
    }

    /** Get status @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> status(String userType, int userId) throws Exception {
        return notAvailable("PasskeyV2.status", "GET passkeyv2/status/{user_type}/{user_id}", "use the client area");
    }

    /** List credentials @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> credentials(String userType, int userId) throws Exception {
        return notAvailable("PasskeyV2.credentials", "GET passkeyv2/credentials/{user_type}/{user_id}", "use the client area");
    }

    /** Delete credential @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> deleteCredential(String userType, int userId, Map<String, Object> data) throws Exception {
        return notAvailable("PasskeyV2.deleteCredential", "POST passkeyv2/credentials/{user_type}/{user_id}/delete", "use the client area");
    }

    /** Send email OTP @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> sendEmailOtp(Map<String, Object> data) throws Exception {
        return notAvailable("PasskeyV2.sendEmailOtp", "POST passkeyv2/email_otp/send", "use the client area");
    }

    /** Verify email OTP @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> verifyEmailOtp(Map<String, Object> data) throws Exception {
        return notAvailable("PasskeyV2.verifyEmailOtp", "POST passkeyv2/email_otp/verify", "use the client area");
    }

    /** Disable MFA @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> disableMfa(String userType, int userId) throws Exception {
        return notAvailable("PasskeyV2.disableMfa", "POST passkeyv2/disable/{user_type}/{user_id}", "use the client area");
    }

}
