using System.Collections.Generic;
using System.Threading.Tasks;

namespace HiTechCloud.SDK.Resources;

public class AiFactory : BaseResource
{
    public AiFactory(HttpClientWrapper http) : base(http) { }

    public async Task<Dictionary<string, object?>> TemplatesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/templates", id));
    }

    public async Task<Dictionary<string, object?>> SaveTemplateAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/templates", id), data);
    }

    public async Task<Dictionary<string, object?>> ProvisioningModeAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/hitechcloud/mode", id));
    }

    public async Task<Dictionary<string, object?>> ExamplesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/hitechcloud/examples", id));
    }

    public async Task<Dictionary<string, object?>> SchemaAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/hitechcloud/schema", id));
    }

    public async Task<Dictionary<string, object?>> FeaturedTemplatesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/templates/featured", id));
    }

    public async Task<Dictionary<string, object?>> TemplateAsync(int id, int templateId)
    {
        return await Http.GetAsync(string.Format("/service/{0}/templates/{1}", id, templateId));
    }

    public async Task<Dictionary<string, object?>> UpdateTemplateAsync(int id, int templateId, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/templates/{1}/update", id, templateId), data);
    }

    public async Task<Dictionary<string, object?>> DeleteTemplateAsync(int id, int templateId)
    {
        return await Http.PostAsync(string.Format("/service/{0}/templates/{1}/delete", id, templateId), null);
    }

    public async Task<Dictionary<string, object?>> InstancesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/instances", id));
    }

    public async Task<Dictionary<string, object?>> CreateInstanceAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/instances", id), data);
    }

    public async Task<Dictionary<string, object?>> InstanceTypesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/instances/types", id));
    }

    public async Task<Dictionary<string, object?>> InstanceAsync(int id, int instanceId)
    {
        return await Http.GetAsync(string.Format("/service/{0}/instances/{1}", id, instanceId));
    }

    public async Task<Dictionary<string, object?>> UpdateInstanceAsync(int id, int instanceId, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/instances/{1}/update", id, instanceId), data);
    }

    public async Task<Dictionary<string, object?>> RestartInstanceAsync(int id, int instanceId)
    {
        return await Http.PostAsync(string.Format("/service/{0}/instances/{1}/restart", id, instanceId), null);
    }

    public async Task<Dictionary<string, object?>> DeleteInstanceAsync(int id, int instanceId)
    {
        return await Http.PostAsync(string.Format("/service/{0}/instances/{1}/delete", id, instanceId), null);
    }

    public async Task<Dictionary<string, object?>> ServiceInstanceAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/instance", id));
    }

    public async Task<Dictionary<string, object?>> SyncInstanceAsync(int id)
    {
        return await Http.PostAsync(string.Format("/service/{0}/instance/sync", id), null);
    }

    public async Task<Dictionary<string, object?>> RestartServiceAsync(int id)
    {
        return await Http.PostAsync(string.Format("/service/{0}/instance/restart", id), null);
    }

    public async Task<Dictionary<string, object?>> UpdateServiceAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/instance/update", id), data);
    }

    public async Task<Dictionary<string, object?>> SshKeysAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/sshkeys", id));
    }

    public async Task<Dictionary<string, object?>> CreateSshKeyAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/sshkeys", id), data);
    }

    public async Task<Dictionary<string, object?>> SshKeyAsync(int id, int keyId)
    {
        return await Http.GetAsync(string.Format("/service/{0}/sshkeys/{1}", id, keyId));
    }

    public async Task<Dictionary<string, object?>> DeleteSshKeyAsync(int id, int keyId)
    {
        return await Http.PostAsync(string.Format("/service/{0}/sshkeys/{1}/delete", id, keyId), null);
    }

    public async Task<Dictionary<string, object?>> SetDefaultSshKeyAsync(int id, int keyId)
    {
        return await Http.PostAsync(string.Format("/service/{0}/sshkeys/{1}/setdefault", id, keyId), null);
    }

    public async Task<Dictionary<string, object?>> VolumesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/volumes", id));
    }

    public async Task<Dictionary<string, object?>> CreateVolumeAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/volumes", id), data);
    }

    public async Task<Dictionary<string, object?>> VolumeTypesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/volumes/types", id));
    }

    public async Task<Dictionary<string, object?>> VolumeAsync(int id, int volumeId)
    {
        return await Http.GetAsync(string.Format("/service/{0}/volumes/{1}", id, volumeId));
    }

    public async Task<Dictionary<string, object?>> DeleteVolumeAsync(int id, int volumeId)
    {
        return await Http.PostAsync(string.Format("/service/{0}/volumes/{1}/delete", id, volumeId), null);
    }

    public async Task<Dictionary<string, object?>> ClustersAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/clusters", id));
    }

    public async Task<Dictionary<string, object?>> CreateClusterAsync(int id, Dictionary<string, object> data)
    {
        return await Http.PostAsync(string.Format("/service/{0}/clusters", id), data);
    }

    public async Task<Dictionary<string, object?>> ClusterTypesAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/clusters/types", id));
    }

    public async Task<Dictionary<string, object?>> ServiceClusterAsync(int id)
    {
        return await Http.GetAsync(string.Format("/service/{0}/cluster", id));
    }

    public async Task<Dictionary<string, object?>> ClusterAsync(int id, int clusterId)
    {
        return await Http.GetAsync(string.Format("/service/{0}/clusters/{1}", id, clusterId));
    }

    public async Task<Dictionary<string, object?>> DeleteClusterAsync(int id, int clusterId)
    {
        return await Http.PostAsync(string.Format("/service/{0}/clusters/{1}/delete", id, clusterId), null);
    }
}
