package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class EmailMfaV2 extends BaseResource {

    public EmailMfaV2(HttpClient http) {
        super(http);
    }

    /** Get status @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> status(String userType, int userId) throws Exception {
        return notAvailable("EmailMfaV2.status", "GET email_mfa_v2/status/{user_type}/{user_id}", "use the client area");
    }

    /** Send OTP @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> send(Map<String, Object> data) throws Exception {
        return notAvailable("EmailMfaV2.send", "POST email_mfa_v2/send", "use the client area");
    }

    /** Verify OTP @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> verify(Map<String, Object> data) throws Exception {
        return notAvailable("EmailMfaV2.verify", "POST email_mfa_v2/verify", "use the client area");
    }

    /** List sessions @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> list(String userType, int userId) throws Exception {
        return notAvailable("EmailMfaV2.list", "GET email_mfa_v2/list/{user_type}/{user_id}", "use the client area");
    }

    /** Revoke all @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> revokeAll(Map<String, Object> data) throws Exception {
        return notAvailable("EmailMfaV2.revokeAll", "POST email_mfa_v2/revokeall", "use the client area");
    }

    /** Disable MFA @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> disable(Map<String, Object> data) throws Exception {
        return notAvailable("EmailMfaV2.disable", "POST email_mfa_v2/disable", "use the client area");
    }

}
