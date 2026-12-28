using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class PasskeyV2 : BaseResource
{
    public PasskeyV2(HttpClientWrapper http) : base(http) { }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> StatusAsync(string userType, int userId)
    {
        return NotAvailable("PasskeyV2.StatusAsync", "GET passkeyv2/status/{user_type}/{user_id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> CredentialsAsync(string userType, int userId)
    {
        return NotAvailable("PasskeyV2.CredentialsAsync", "GET passkeyv2/credentials/{user_type}/{user_id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> DeleteCredentialAsync(string userType, int userId, Dictionary<string, object> data)
    {
        return NotAvailable("PasskeyV2.DeleteCredentialAsync", "POST passkeyv2/credentials/{user_type}/{user_id}/delete", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> SendEmailOtpAsync(Dictionary<string, object> data)
    {
        return NotAvailable("PasskeyV2.SendEmailOtpAsync", "POST passkeyv2/email_otp/send", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> VerifyEmailOtpAsync(Dictionary<string, object> data)
    {
        return NotAvailable("PasskeyV2.VerifyEmailOtpAsync", "POST passkeyv2/email_otp/verify", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> DisableMfaAsync(string userType, int userId)
    {
        return NotAvailable("PasskeyV2.DisableMfaAsync", "POST passkeyv2/disable/{user_type}/{user_id}", "use the client area");
    }
}
