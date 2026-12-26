using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Partner : BaseResource
{
    public Partner(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> InfoAsync()
    {
        return await Http.GetAsync("/partner");
    }

    public async Task<Dictionary<string, object?>> ApplyAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/partner/apply", data);
    }

    public async Task<Dictionary<string, object?>> TiersAsync()
    {
        return await Http.GetAsync("/partner/tiers");
    }

    public async Task<Dictionary<string, object?>> PricingAsync()
    {
        return await Http.GetAsync("/partner/pricing");
    }

    public async Task<Dictionary<string, object?>> CustomersAsync()
    {
        return await Http.GetAsync("/partner/customers");
    }

    public async Task<Dictionary<string, object?>> EarningsAsync()
    {
        return await Http.GetAsync("/partner/earnings");
    }

    public async Task<Dictionary<string, object?>> WalletAsync()
    {
        return await Http.GetAsync("/partner/wallet");
    }

    public async Task<Dictionary<string, object?>> PayoutsAsync()
    {
        return await Http.GetAsync("/partner/payouts");
    }

    public async Task<Dictionary<string, object?>> RequestPayoutAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/partner/payouts", data);
    }

    public async Task<Dictionary<string, object?>> LeadsAsync()
    {
        return await Http.GetAsync("/partner/leads");
    }

    public async Task<Dictionary<string, object?>> CreateLeadAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/partner/leads", data);
    }

    public async Task<Dictionary<string, object?>> ReferralAsync()
    {
        return await Http.GetAsync("/partner/referral");
    }

    public async Task<Dictionary<string, object?>> RatesAsync()
    {
        return await Http.GetAsync("/partner/rates");
    }
}
