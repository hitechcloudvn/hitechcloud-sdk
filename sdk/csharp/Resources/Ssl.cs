using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Ssl : BaseResource
{
    public Ssl(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> CertificatesAsync()
    {
        return await Http.GetAsync("/certificate");
    }

    public async Task<Dictionary<string, object?>> CertificateAsync(int id)
    {
        return await Http.GetAsync(string.Format("/certificate/{0}", id));
    }

    public async Task<Dictionary<string, object?>> CertificateCrtAsync(int id)
    {
        return await Http.GetAsync(string.Format("/certificate/{0}/crt", id));
    }

    public async Task<Dictionary<string, object?>> OrdersAsync()
    {
        return await Http.GetAsync("/certificate/order");
    }

    public async Task<Dictionary<string, object?>> CreateOrderAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/certificate/order", data);
    }

    public async Task<Dictionary<string, object?>> OrderSoftwareAsync(int productId)
    {
        return await Http.GetAsync(string.Format("/certificate/order/{0}/software", productId));
    }
}
