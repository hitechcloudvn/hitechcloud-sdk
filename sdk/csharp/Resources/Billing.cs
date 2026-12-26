using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Billing : BaseResource
{
    public Billing(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> BalanceAsync()
    {
        return await Http.GetAsync("/balance");
    }

    public async Task<Dictionary<string, object?>> InvoicesAsync()
    {
        return await Http.GetAsync("/invoice");
    }

    public async Task<Dictionary<string, object?>> InvoiceAsync(int id)
    {
        return await Http.GetAsync(string.Format("/invoice/{0}", id));
    }

    public async Task<Dictionary<string, object?>> InvoiceCreditAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/invoice/{0}/credit", id), data);
    }

    public async Task<Dictionary<string, object?>> PaymentsAsync()
    {
        return await Http.GetAsync("/payment");
    }

    public async Task<Dictionary<string, object?>> PaymentFeesAsync()
    {
        return await Http.GetAsync("/payment/fees");
    }
}
