using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class AffiliatesAdvanced : BaseResource
{
    public AffiliatesAdvanced(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> InfoAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/info", clientId));
    }

    public async Task<Dictionary<string, object?>> StatsAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/stats", clientId));
    }

    public async Task<Dictionary<string, object?>> CommissionPlansAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/commission-plans", clientId));
    }

    public async Task<Dictionary<string, object?>> VouchersAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/vouchers", clientId));
    }

    public async Task<Dictionary<string, object?>> CommissionsAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/commissions", clientId));
    }

    public async Task<Dictionary<string, object?>> ReferralsAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/referrals", clientId));
    }

    public async Task<Dictionary<string, object?>> PayoutsAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/payouts", clientId));
    }

    public async Task<Dictionary<string, object?>> CampaignsAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/campaigns", clientId));
    }

    public async Task<Dictionary<string, object?>> AuditAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/affiliates_adv/{0}/audit", clientId));
    }

    public async Task<Dictionary<string, object?>> ActivateAsync(int clientId, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/affiliates_adv/{0}/activate", clientId), data);
    }

    public async Task<Dictionary<string, object?>> SetCommissionPlanAsync(int clientId, int commissionId)
    {
        return await Http.PostAsync(string.Format("/affiliates_adv/{0}/commission-plan/{1}", clientId, commissionId), null);
    }

    public async Task<Dictionary<string, object?>> CreateVoucherAsync(int clientId, int planId, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/affiliates_adv/{0}/vouchers/{1}", clientId, planId), data);
    }

    public async Task<Dictionary<string, object?>> DeleteVoucherAsync(int clientId, int voucherId)
    {
        return await Http.DeleteAsync(string.Format("/affiliates_adv/{0}/vouchers/{1}", clientId, voucherId));
    }

    public async Task<Dictionary<string, object?>> SetLandingPageAsync(int clientId, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/affiliates_adv/{0}/landing-page", clientId), data);
    }
}
