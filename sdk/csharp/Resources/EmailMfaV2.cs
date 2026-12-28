using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class EmailMfaV2 : BaseResource
{
    public EmailMfaV2(HttpClientWrapper http) : base(http) { }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> StatusAsync(string userType, int userId)
    {
        return NotAvailable("EmailMfaV2.StatusAsync", "GET email_mfa_v2/status/{user_type}/{user_id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> SendAsync(Dictionary<string, object> data)
    {
        return NotAvailable("EmailMfaV2.SendAsync", "POST email_mfa_v2/send", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> VerifyAsync(Dictionary<string, object> data)
    {
        return NotAvailable("EmailMfaV2.VerifyAsync", "POST email_mfa_v2/verify", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> ListAsync(string userType, int userId)
    {
        return NotAvailable("EmailMfaV2.ListAsync", "GET email_mfa_v2/list/{user_type}/{user_id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> RevokeAllAsync(Dictionary<string, object> data)
    {
        return NotAvailable("EmailMfaV2.RevokeAllAsync", "POST email_mfa_v2/revokeall", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> DisableAsync(Dictionary<string, object> data)
    {
        return NotAvailable("EmailMfaV2.DisableAsync", "POST email_mfa_v2/disable", "use the client area");
    }
}
