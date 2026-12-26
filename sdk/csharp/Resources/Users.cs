using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Users : BaseResource
{
    public Users(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> DetailsAsync()
    {
        return await Http.GetAsync("/details");
    }

    public async Task<Dictionary<string, object?>> UpdateDetailsAsync(Dictionary<string, object> data)
    {
        return await Http.PutAsync("/details", data);
    }

    public async Task<Dictionary<string, object?>> LogsAsync()
    {
        return await Http.GetAsync("/logs");
    }
}
