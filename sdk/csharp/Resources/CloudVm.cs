using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class CloudVm : BaseResource
{
    public CloudVm(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> UpgradeAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/upgrade", id));
    }

    public async Task<Dictionary<string, object?>> DoUpgradeAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/upgrade", id), data);
    }

    public async Task<Dictionary<string, object?>> ResourcesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/resources", id));
    }

    public async Task<Dictionary<string, object?>> TemplateAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/templates/{1}", id, vmid));
    }

    public async Task<Dictionary<string, object?>> MemoryUsageAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/usage/memory", id, vmid));
    }

    public async Task<Dictionary<string, object?>> VmImagesAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/images", id, vmid));
    }

    public async Task<Dictionary<string, object?>> CreateVmImageAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/images", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> BootOrderAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/boot", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> TuntapAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/tuntap", id, vmid), data);
    }
}
