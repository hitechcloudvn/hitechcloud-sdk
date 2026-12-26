using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class CloudInstance : BaseResource
{
    public CloudInstance(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> VmsAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms", id));
    }

    public async Task<Dictionary<string, object?>> CreateVmAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms", id), data);
    }

    public async Task<Dictionary<string, object?>> VmAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}", id, vmid));
    }

    public async Task<Dictionary<string, object?>> DeleteVmAsync(int id, int vmid)
    {
        return await Http.DeleteAsync(string.Format("/service/{0}/vms/{1}", id, vmid));
    }

    public async Task<Dictionary<string, object?>> UpdateVmAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/service/{0}/vms/{1}", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> StopVmAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/stop", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> StartVmAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/start", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> RebootVmAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/reboot", id, vmid), null);
    }

    public async Task<Dictionary<string, object?>> ResetPasswordAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/resetpwd", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> RebuildVmAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/rebuild", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> VmIpsAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/ips", id, vmid));
    }

    public async Task<Dictionary<string, object?>> AddVmIpAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/ips", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> VmInterfacesAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/interfaces", id, vmid));
    }

    public async Task<Dictionary<string, object?>> CpuUsageAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/usage/cpu", id, vmid));
    }

    public async Task<Dictionary<string, object?>> NetUsageAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/usage/net", id, vmid));
    }

    public async Task<Dictionary<string, object?>> DiskUsageAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/usage/disk", id, vmid));
    }

    public async Task<Dictionary<string, object?>> StorageAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/storage", id, vmid));
    }

    public async Task<Dictionary<string, object?>> UpdateStorageAsync(int id, int vmid, int diskid, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/service/{0}/vms/{1}/storage/{2}", id, vmid, diskid), data);
    }

    public async Task<Dictionary<string, object?>> ImagesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/images", id));
    }

    public async Task<Dictionary<string, object?>> CreateImageAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/images", id), data);
    }

    public async Task<Dictionary<string, object?>> InterfaceIpsAsync(int id, int vmid, string iface)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/interfaces/{2}/ips", id, vmid, iface));
    }

    public async Task<Dictionary<string, object?>> DeleteVmIpAsync(int id, int vmid, int ipid)
    {
        return await Http.DeleteAsync(string.Format("/service/{0}/vms/{1}/ips/{2}", id, vmid, ipid));
    }

    public async Task<Dictionary<string, object?>> VmRdnsAsync(int id, int vmid)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/rdns", id, vmid));
    }

    public async Task<Dictionary<string, object?>> SetVmRdnsAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/rdns", id, vmid), data);
    }

    public async Task<Dictionary<string, object?>> RebuildNetworkAsync(int id, int vmid)
    {
        return await Http.PostAsync(string.Format("/service/{0}/vms/{1}/rebuild_network", id, vmid), null);
    }
}
