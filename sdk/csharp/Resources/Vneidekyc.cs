using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Vneidekyc : BaseResource
{
    public Vneidekyc(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> EkycSessionAsync()
    {
        return await Http.GetAsync("/vneidekyc/ekyc/session");
    }

    public async Task<Dictionary<string, object?>> GetSessionAsync(string sessionHash)
    {
        return await Http.GetAsync(string.Format("/vneidekyc/ekyc/session/{0}", sessionHash));
    }

    public async Task<Dictionary<string, object?>> ListSessionsAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/vneidekyc/ekyc/list/{0}", clientId));
    }

    public async Task<Dictionary<string, object?>> UploadAsync(string sessionHash, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/vneidekyc/ekyc/{0}/upload", sessionHash), data);
    }

    public async Task<Dictionary<string, object?>> SubmitAsync(string sessionHash)
    {
        return await Http.PostAsync(string.Format("/vneidekyc/ekyc/{0}/submit", sessionHash), null);
    }

    public async Task<Dictionary<string, object?>> CancelAsync(string sessionHash)
    {
        return await Http.PostAsync(string.Format("/vneidekyc/ekyc/{0}/cancel", sessionHash), null);
    }

    public async Task<Dictionary<string, object?>> AcceptAsync(string sessionHash)
    {
        return await Http.PostAsync(string.Format("/vneidekyc/ekyc/{0}/accept", sessionHash), null);
    }

    public async Task<Dictionary<string, object?>> RejectAsync(string sessionHash)
    {
        return await Http.PostAsync(string.Format("/vneidekyc/ekyc/{0}/reject", sessionHash), null);
    }

    public async Task<Dictionary<string, object?>> OrgLookupAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/vneidekyc/org/lookup", data);
    }

    public async Task<Dictionary<string, object?>> OrgStartAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/vneidekyc/org/start", data);
    }

    public async Task<Dictionary<string, object?>> OrgSessionAsync(string orgHash)
    {
        return await Http.GetAsync(string.Format("/vneidekyc/org/{0}", orgHash));
    }

    public async Task<Dictionary<string, object?>> OrgAcceptAsync(string orgHash)
    {
        return await Http.PostAsync(string.Format("/vneidekyc/org/{0}/accept", orgHash), null);
    }

    public async Task<Dictionary<string, object?>> OrgRejectAsync(string orgHash)
    {
        return await Http.PostAsync(string.Format("/vneidekyc/org/{0}/reject", orgHash), null);
    }

    public async Task<Dictionary<string, object?>> PdfUploadAsync(Dictionary<string, object> data)
    {
        return await Http.PostAsync("/vneidekyc/pdf/upload", data);
    }

    public async Task<Dictionary<string, object?>> PdfStatusAsync(string pdfHash)
    {
        return await Http.GetAsync(string.Format("/vneidekyc/pdf/{0}", pdfHash));
    }

    public async Task<Dictionary<string, object?>> ClientStatusAsync(int clientId)
    {
        return await Http.GetAsync(string.Format("/vneidekyc/client/{0}/status", clientId));
    }
}
