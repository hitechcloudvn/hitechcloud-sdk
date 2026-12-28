using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class CloudService : BaseResource
{
    public CloudService(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> ShutdownAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/shutdown", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> ResetAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/reset", id, vmid), null);
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> SetHostnameAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return NotAvailable("CloudService.SetHostnameAsync", "POST service/{id}/vms/{vmid}/hostname", "use BareMetal.SetHostnameAsync (service/{id}/hostname)");
    }

    public async Task<Dictionary<string, object?>> IpPoolAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/ippool", id, vmid));
    }

    public async Task<Dictionary<string, object?>> AssignIpAsync(int id, int vmid, string pool)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/ippool/{2}", id, vmid, pool), null);
    }

    public async Task<Dictionary<string, object?>> NetworksAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/networks", id));
    }

    public async Task<Dictionary<string, object?>> CreateInterfaceAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/interfaces", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> GetInterfaceAsync(int id, int vmid, string iface)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/interfaces/{2}", id, vmid, iface));
    }

    public async Task<Dictionary<string, object?>> UpdateInterfaceAsync(int id, int vmid, string iface, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/service/{0}/vms/{1}/interfaces/{2}", id, vmid, iface), data);
    }

    public async Task<Dictionary<string, object?>> DeleteInterfaceAsync(int id, int vmid, string iface)
    {
        return await Http.DeleteAsync(string.Format("/service/{0}/vms/{1}/interfaces/{2}", id, vmid, iface));
    }
}
