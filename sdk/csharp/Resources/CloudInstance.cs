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

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> AddVmIpAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return NotAvailable("CloudInstance.AddVmIpAsync", "POST service/{id}/vms/{vmid}/ips", "IPs are listed with CloudInstance.VmIpsAsync; add/remove them in the client area");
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

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> DiskUsageAsync(int id, int vmid)
    {
        return NotAvailable("CloudInstance.DiskUsageAsync", "GET service/{id}/vms/{vmid}/usage/disk", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> StorageAsync(int id, int vmid)
    {
        return NotAvailable("CloudInstance.StorageAsync", "GET service/{id}/vms/{vmid}/storage", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> UpdateStorageAsync(int id, int vmid, int diskid, Dictionary<string, object> data)
    {
        return NotAvailable("CloudInstance.UpdateStorageAsync", "PUT service/{id}/vms/{vmid}/storage/{disk_id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> ImagesAsync(int id)
    {
        return NotAvailable("CloudInstance.ImagesAsync", "GET service/{id}/images", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> CreateImageAsync(int id, Dictionary<string, object> data)
    {
        return NotAvailable("CloudInstance.CreateImageAsync", "POST service/{id}/images", "use the client area");
    }

    public async Task<Dictionary<string, object?>> InterfaceIpsAsync(int id, int vmid, string iface)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vms/{1}/ips", id, vmid), new Dictionary<string, string> { ["iface"] = iface });
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> DeleteVmIpAsync(int id, int vmid, int ipid)
    {
        return NotAvailable("CloudInstance.DeleteVmIpAsync", "DELETE service/{id}/vms/{vmid}/ips/{ip_id}", "IPs are listed with CloudInstance.VmIpsAsync; add/remove them in the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> VmRdnsAsync(int id, int vmid)
    {
        return NotAvailable("CloudInstance.VmRdnsAsync", "GET service/{id}/vms/{vmid}/rdns", "use NetworkServices.RdnsAsync/SetRdnsAsync (service/{id}/rdns)");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> SetVmRdnsAsync(int id, int vmid, Dictionary<string, object> data)
    {
        return NotAvailable("CloudInstance.SetVmRdnsAsync", "POST service/{id}/vms/{vmid}/rdns", "use NetworkServices.RdnsAsync/SetRdnsAsync (service/{id}/rdns)");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> RebuildNetworkAsync(int id, int vmid)
    {
        return NotAvailable("CloudInstance.RebuildNetworkAsync", "POST service/{id}/vms/{vmid}/rebuild_network", "use the client area");
    }
}
