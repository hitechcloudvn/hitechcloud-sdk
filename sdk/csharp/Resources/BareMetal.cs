using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class BareMetal : BaseResource
{
    public BareMetal(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> ReinstallTemplatesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/reinstall/templates", id));
    }

    public async Task<Dictionary<string, object?>> CancelDiagAsync(int id)
    {
        return await Http.PostAsync(string.Format("/service/{0}/diag/cancel", id), null);
    }

    public async Task<Dictionary<string, object?>> DiagTemplatesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/diag/templates", id));
    }

    public async Task<Dictionary<string, object?>> DiagAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/diag", id));
    }

    public async Task<Dictionary<string, object?>> RunDiagAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/diag", id), data);
    }

    public async Task<Dictionary<string, object?>> RescueTemplatesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/rescue/templates", id));
    }

    public async Task<Dictionary<string, object?>> RescueAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/rescue", id));
    }

    public async Task<Dictionary<string, object?>> EnterRescueAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/rescue", id), data);
    }

    public async Task<Dictionary<string, object?>> CancelRescueAsync(int id)
    {
        return await Http.PostAsync(string.Format("/service/{0}/rescue/cancel", id), null);
    }

    public async Task<Dictionary<string, object?>> InfoAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/info", id));
    }

    public async Task<Dictionary<string, object?>> SetHostnameAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/hostname", id), data);
    }

    public async Task<Dictionary<string, object?>> IpsAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/ips", id));
    }

    public async Task<Dictionary<string, object?>> AddIpAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/ips", id), data);
    }

    public async Task<Dictionary<string, object?>> VlansAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/vlans", id));
    }

    public async Task<Dictionary<string, object?>> IpAsync(int id, string ip)
    {
        return await Http.GetAsync(string.Format("/service/{0}/ips/{1}", id, ip));
    }

    public async Task<Dictionary<string, object?>> UpdateIpAsync(int id, string ip, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/ips/{1}", id, ip), data);
    }

    public async Task<Dictionary<string, object?>> ReinstallAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/reinstall", id));
    }

    public async Task<Dictionary<string, object?>> DoReinstallAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/reinstall", id), data);
    }

    public async Task<Dictionary<string, object?>> StatusAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/status", id));
    }

    /// <summary>
    /// POST /service/{id}/poweron, /poweroff or /reboot. Accepted actions (case-insensitive): poweron, on, start;
    /// poweroff, off, stop, shutdown; reboot, restart, reset. Anything else throws <see cref="ArgumentException"/>.
    /// </summary>
    public async Task<Dictionary<string, object?>> PowerAsync(int id, string action, Dictionary<string, object>? data = null)
    {
        return await Http.PostAsync(string.Format("/service/{0}/{1}", id, PowerRoute(action)), data);
    }

    internal static string PowerRoute(string? action) => (action ?? "").Trim().ToLowerInvariant() switch
    {
        "poweron" or "on" or "start" => "poweron",
        "poweroff" or "off" or "stop" or "shutdown" => "poweroff",
        "reboot" or "restart" or "reset" => "reboot",
        _ => throw new ArgumentException($"Unsupported power action: {action} (use poweron, poweroff or reboot)", nameof(action)),
    };

    public async Task<Dictionary<string, object?>> ServerStockAsync()
    {
        return await Http.GetAsync("/serverstock");
    }
}
