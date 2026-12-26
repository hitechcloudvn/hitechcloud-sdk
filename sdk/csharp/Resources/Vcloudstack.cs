using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Vcloudstack : BaseResource
{
    public Vcloudstack(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> RescueAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/rescue", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> UnrescueAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/unrescue", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> ConsoleAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/console", id, vmid));
    }

    public async Task<Dictionary<string, object?>> UsageAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/usage", id, vmid));
    }
}
