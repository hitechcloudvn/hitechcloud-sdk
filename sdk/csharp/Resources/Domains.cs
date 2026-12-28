using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Domains : BaseResource
{
    public Domains(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> WhoisAsync(string domain)
    {
        return await Http.GetAsync(string.Format("/whois/{0}", domain));
    }

    public async Task<Dictionary<string, object?>> DomainsAsync()
    {
        return await Http.GetAsync("/domain");
    }

    public async Task<Dictionary<string, object?>> DomainAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}", id));
    }

    public async Task<Dictionary<string, object?>> DomainByNameAsync(string name)
    {
        return await Http.GetAsync(string.Format("/domain/name/{0}", name));
    }

    public async Task<Dictionary<string, object?>> NameserversAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/ns", id));
    }

    public async Task<Dictionary<string, object?>> UpdateNameserversAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/domain/{0}/ns", id), data);
    }

    public async Task<Dictionary<string, object?>> EppCodeAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/epp", id));
    }

    public async Task<Dictionary<string, object?>> SyncDomainAsync(int id)
    {
        return await Http.PostAsync(string.Format("/domain/{0}/sync", id));
    }

    public async Task<Dictionary<string, object?>> ReglockAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/reglock", id));
    }

    public async Task<Dictionary<string, object?>> UpdateReglockAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/domain/{0}/reglock", id), data);
    }

    public async Task<Dictionary<string, object?>> IdProtectionAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/domain/{0}/idprotection", id), data);
    }

    public async Task<Dictionary<string, object?>> DomainContactsAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/contact", id));
    }

    public async Task<Dictionary<string, object?>> UpdateContactsAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/domain/{0}/contact", id), data);
    }

    public async Task<Dictionary<string, object?>> EmailForwardingAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/emforwarding", id));
    }

    public async Task<Dictionary<string, object?>> UpdateEmailForwardingAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PutAsync(string.Format("/domain/{0}/emforwarding", id), data);
    }

    public async Task<Dictionary<string, object?>> AvailabilityAsync(string domain)
    {
        return await Http.PostAsync("/domain/lookup", new Dictionary<string, object> { ["name"] = domain });
    }

    public async Task<Dictionary<string, object?>> OrdersAsync()
    {
        return await Http.GetAsync("/domain/order");
    }

    public async Task<Dictionary<string, object?>> CreateOrderAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/domain/order", data);
    }

    public async Task<Dictionary<string, object?>> OrderFormAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/order/{0}/form", id));
    }

    public async Task<Dictionary<string, object?>> RenewDomainAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/domain/{0}/renew", id), data);
    }

    public async Task<Dictionary<string, object?>> WhoisLookupAsync(string domain)
    {
        return await Http.GetAsync(string.Format("/whoislookup/{0}", domain));
    }

    public async Task<Dictionary<string, object?>> DocumentsAsync(int id)
    {
        return await Http.GetAsync(string.Format("/domain/{0}/documents", id));
    }
}
