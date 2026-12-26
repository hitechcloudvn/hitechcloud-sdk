using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Virtualizor : BaseResource
{
    public Virtualizor(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> SuspendAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/suspend", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> UnsuspendAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/unsuspend", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> RebuildAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/rebuild", id, vmid));
    }

    public async Task<Dictionary<string, object?>> AddSshKeyAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/addsshkey", id, vmid), data);
    }
}
