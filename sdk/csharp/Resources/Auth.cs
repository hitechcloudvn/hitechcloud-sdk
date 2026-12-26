using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Auth : BaseResource
{
    public Auth(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> LoginAsync(string email, string password)
    {
        return await Http.LoginAsync(email, password);
    }

    public async Task<Dictionary<string, object?>> LogoutAsync()
    {
        return await Http.PostAsync("/logout", null);
    }

    public async Task<Dictionary<string, object?>> RefreshTokenAsync()
    {
        return await Http.RefreshAsync();
    }

    public async Task<Dictionary<string, object?>> RevokeTokenAsync()
    {
        return await Http.PostAsync("/revoke", null);
    }

    public async Task<Dictionary<string, object?>> PasswordResetAsync(string email)
    {
        return await Http.AnonymousAsync("POST", "/passwordreset", new Dictionary<string, object> { ["email"] = email });
    }

    public async Task<Dictionary<string, object?>> SignupAsync(string email, string password, string firstName, string lastName)
    {
        return await Http.AnonymousAsync("POST", "/signup", new Dictionary<string, object> { ["email"] = email, ["password"] = password, ["first_name"] = firstName, ["last_name"] = lastName });
    }
}
