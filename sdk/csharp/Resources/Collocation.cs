using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Collocation : BaseResource
{
    public Collocation(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> PduAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/pdu", id));
    }

    public async Task<Dictionary<string, object?>> PduPortAsync(int id, int port)
    {
        return await Http.GetAsync(string.Format("/service/{0}/pdu/{1}", id, port));
    }

    public async Task<Dictionary<string, object?>> TogglePduPortAsync(int id, int port, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/pdu/{1}", id, port), data);
    }
}
