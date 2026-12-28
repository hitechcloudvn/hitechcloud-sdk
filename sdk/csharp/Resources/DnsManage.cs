using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class DnsManage : BaseResource
{
    public DnsManage(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> RegisterDnsAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/domain/{0}/reg", id), data);
    }

    public async Task<Dictionary<string, object?>> DnsRecordsAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/dns", id));
    }

    public async Task<Dictionary<string, object?>> CreateDnsRecordAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/domain/{0}/dns", id), data);
    }

    public async Task<Dictionary<string, object?>> UpdateDnsRecordAsync(int id, int index, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/domain/{0}/dns/{1}", id, index), data);
    }

    public async Task<Dictionary<string, object?>> DeleteDnsRecordAsync(int id, int index)
    {
        return await Http.DeleteAsync(string.Format("/domain/{0}/dns/{1}", id, index));
    }

    public async Task<Dictionary<string, object?>> DnsTypesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/dns/types", id));
    }

    public async Task<Dictionary<string, object?>> DnssecFlagsAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/dnssec/flags", id));
    }

    public async Task<Dictionary<string, object?>> DnssecAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/dnssec", id));
    }

    public async Task<Dictionary<string, object?>> CreateDnssecAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/domain/{0}/dnssec", id), data);
    }

    /// <summary>DELETE /domain/{id}/dnssec/{key}: removes one DNSSEC key. A missing key throws <see cref="ArgumentException"/>.</summary>
    public async Task<Dictionary<string, object?>> DeleteDnssecAsync(int id, string? key = null)
    {
        if (string.IsNullOrEmpty(key))
            throw new ArgumentException("DeleteDnssecAsync needs the DNSSEC key (DELETE domain/{id}/dnssec/{key})", nameof(key));
        return await Http.DeleteAsync(string.Format("/domain/{0}/dnssec/{1}", id, Uri.EscapeDataString(key)));
    }
}
