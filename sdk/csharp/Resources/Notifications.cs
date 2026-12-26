using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class Notifications : BaseResource
{
    public Notifications(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> NotificationsAsync()
    {
        return await Http.GetAsync("/notifications");
    }

    public async Task<Dictionary<string, object?>> NewNotificationsAsync()
    {
        return await Http.GetAsync("/notifications/new");
    }

    public async Task<Dictionary<string, object?>> AcknowledgeAsync(int id)
    {
        return await Http.PutAsync(string.Format("/notifications/{0}/ack", id), null);
    }
}
