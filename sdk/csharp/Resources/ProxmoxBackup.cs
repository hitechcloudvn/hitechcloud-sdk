using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class ProxmoxBackup : BaseResource
{
    public ProxmoxBackup(HttpClientWrapper http) : base(http) { }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> PbsAsync(int id)
    {
        return NotAvailable("ProxmoxBackup.PbsAsync", "GET service/{id}/pbs", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> CredentialsAsync(int id)
    {
        return NotAvailable("ProxmoxBackup.CredentialsAsync", "GET service/{id}/pbs/credentials", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> UsageAsync(int id)
    {
        return NotAvailable("ProxmoxBackup.UsageAsync", "GET service/{id}/pbs/usage", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> MetricsAsync(int id)
    {
        return NotAvailable("ProxmoxBackup.MetricsAsync", "GET service/{id}/pbs/metrics", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> SnapshotsAsync(int id)
    {
        return NotAvailable("ProxmoxBackup.SnapshotsAsync", "GET service/{id}/pbs/snapshots", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> GroupsAsync(int id)
    {
        return NotAvailable("ProxmoxBackup.GroupsAsync", "GET service/{id}/pbs/groups", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> ChangePasswordAsync(int id, Dictionary<string, object> data)
    {
        return NotAvailable("ProxmoxBackup.ChangePasswordAsync", "POST service/{id}/pbs/password", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> CreateTokenAsync(int id, Dictionary<string, object> data)
    {
        return NotAvailable("ProxmoxBackup.CreateTokenAsync", "POST service/{id}/pbs/token", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> DeleteTokenAsync(int id)
    {
        return NotAvailable("ProxmoxBackup.DeleteTokenAsync", "DELETE service/{id}/pbs/token", "use the client area");
    }
}
