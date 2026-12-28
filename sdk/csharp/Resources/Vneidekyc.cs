using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Vneidekyc : BaseResource
{
    public Vneidekyc(HttpClientWrapper http) : base(http) { }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> EkycSessionAsync()
    {
        return NotAvailable("Vneidekyc.EkycSessionAsync", "GET vneidekyc/ekyc/session", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> GetSessionAsync(string sessionHash)
    {
        return NotAvailable("Vneidekyc.GetSessionAsync", "GET vneidekyc/ekyc/session/{id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> ListSessionsAsync(int clientId)
    {
        return NotAvailable("Vneidekyc.ListSessionsAsync", "GET vneidekyc/ekyc/list/{id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> UploadAsync(string sessionHash, Dictionary<string, object> data)
    {
        return NotAvailable("Vneidekyc.UploadAsync", "POST vneidekyc/ekyc/{id}/upload", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> SubmitAsync(string sessionHash)
    {
        return NotAvailable("Vneidekyc.SubmitAsync", "POST vneidekyc/ekyc/{id}/submit", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> CancelAsync(string sessionHash)
    {
        return NotAvailable("Vneidekyc.CancelAsync", "POST vneidekyc/ekyc/{id}/cancel", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> AcceptAsync(string sessionHash)
    {
        return NotAvailable("Vneidekyc.AcceptAsync", "POST vneidekyc/ekyc/{id}/accept", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> RejectAsync(string sessionHash)
    {
        return NotAvailable("Vneidekyc.RejectAsync", "POST vneidekyc/ekyc/{id}/reject", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> OrgLookupAsync(Dictionary<string, object> data)
    {
        return NotAvailable("Vneidekyc.OrgLookupAsync", "POST vneidekyc/org/lookup", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> OrgStartAsync(Dictionary<string, object> data)
    {
        return NotAvailable("Vneidekyc.OrgStartAsync", "POST vneidekyc/org/start", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> OrgSessionAsync(string orgHash)
    {
        return NotAvailable("Vneidekyc.OrgSessionAsync", "GET vneidekyc/org/{id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> OrgAcceptAsync(string orgHash)
    {
        return NotAvailable("Vneidekyc.OrgAcceptAsync", "POST vneidekyc/org/{id}/accept", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> OrgRejectAsync(string orgHash)
    {
        return NotAvailable("Vneidekyc.OrgRejectAsync", "POST vneidekyc/org/{id}/reject", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> PdfUploadAsync(Dictionary<string, object> data)
    {
        return NotAvailable("Vneidekyc.PdfUploadAsync", "POST vneidekyc/pdf/upload", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> PdfStatusAsync(string pdfHash)
    {
        return NotAvailable("Vneidekyc.PdfStatusAsync", "GET vneidekyc/pdf/{id}", "use the client area");
    }

    [Obsolete("Not available in the HiTechCloud User API; always fails with EndpointNotAvailableException.")]
    public Task<Dictionary<string, object?>> ClientStatusAsync(int clientId)
    {
        return NotAvailable("Vneidekyc.ClientStatusAsync", "GET vneidekyc/client/{id}/status", "use the client area");
    }
}
