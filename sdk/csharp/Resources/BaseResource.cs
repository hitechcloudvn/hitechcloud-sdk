using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class BaseResource
{
    protected readonly HttpClientWrapper Http;

    public BaseResource(HttpClientWrapper http) => Http = http;

    /// <summary>A faulted task with <see cref="EndpointNotAvailableException"/>: the endpoint is not part of the User API.</summary>
    protected static Task<Dictionary<string, object?>> NotAvailable(string method, string route, string hint) =>
        Task.FromException<Dictionary<string, object?>>(new EndpointNotAvailableException(
            $"{method} is not available in the HiTechCloud User API ({route}); {hint}"));
}
