package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class AiFactory extends BaseResource {

    public AiFactory(HttpClient http) {
        super(http);
    }

    /** List templates */
    public Map<String, Object> templates(int id) throws Exception {
        return http.get(String.format("/service/%s/templates", id));
    }

    /** Save template */
    public Map<String, Object> saveTemplate(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/templates", id), data);
    }

    /** Get provisioning mode */
    public Map<String, Object> provisioningMode(int id) throws Exception {
        return http.get(String.format("/service/%s/hitechcloud/mode", id));
    }

    /** Get examples */
    public Map<String, Object> examples(int id) throws Exception {
        return http.get(String.format("/service/%s/hitechcloud/examples", id));
    }

    /** Get schema */
    public Map<String, Object> schema(int id) throws Exception {
        return http.get(String.format("/service/%s/hitechcloud/schema", id));
    }

    /** Get featured templates */
    public Map<String, Object> featuredTemplates(int id) throws Exception {
        return http.get(String.format("/service/%s/templates/featured", id));
    }

    /** Get template */
    public Map<String, Object> template(int id, int templateId) throws Exception {
        return http.get(String.format("/service/%s/templates/%s", id, templateId));
    }

    /** Update template */
    public Map<String, Object> updateTemplate(int id, int templateId, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/templates/%s/update", id, templateId), data);
    }

    /** Delete template */
    public Map<String, Object> deleteTemplate(int id, int templateId) throws Exception {
        return http.post(String.format("/service/%s/templates/%s/delete", id, templateId), null);
    }

    /** List instances */
    public Map<String, Object> instances(int id) throws Exception {
        return http.get(String.format("/service/%s/instances", id));
    }

    /** Create instance */
    public Map<String, Object> createInstance(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/instances", id), data);
    }

    /** Get instance types */
    public Map<String, Object> instanceTypes(int id) throws Exception {
        return http.get(String.format("/service/%s/instances/types", id));
    }

    /** Get instance */
    public Map<String, Object> instance(int id, int instanceId) throws Exception {
        return http.get(String.format("/service/%s/instances/%s", id, instanceId));
    }

    /** Update instance */
    public Map<String, Object> updateInstance(int id, int instanceId, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/instances/%s/update", id, instanceId), data);
    }

    /** Restart instance */
    public Map<String, Object> restartInstance(int id, int instanceId) throws Exception {
        return http.post(String.format("/service/%s/instances/%s/restart", id, instanceId), null);
    }

    /** Delete instance */
    public Map<String, Object> deleteInstance(int id, int instanceId) throws Exception {
        return http.post(String.format("/service/%s/instances/%s/delete", id, instanceId), null);
    }

    /** Get service instance */
    public Map<String, Object> serviceInstance(int id) throws Exception {
        return http.get(String.format("/service/%s/instance", id));
    }

    /** Sync instance */
    public Map<String, Object> syncInstance(int id) throws Exception {
        return http.post(String.format("/service/%s/instance/sync", id), null);
    }

    /** Restart service */
    public Map<String, Object> restartService(int id) throws Exception {
        return http.post(String.format("/service/%s/instance/restart", id), null);
    }

    /** Update service */
    public Map<String, Object> updateService(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/instance/update", id), data);
    }

    /** List SSH keys */
    public Map<String, Object> sshKeys(int id) throws Exception {
        return http.get(String.format("/service/%s/sshkeys", id));
    }

    /** Create SSH key */
    public Map<String, Object> createSshKey(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/sshkeys", id), data);
    }

    /** Get SSH key */
    public Map<String, Object> sshKey(int id, int keyId) throws Exception {
        return http.get(String.format("/service/%s/sshkeys/%s", id, keyId));
    }

    /** Delete SSH key */
    public Map<String, Object> deleteSshKey(int id, int keyId) throws Exception {
        return http.post(String.format("/service/%s/sshkeys/%s/delete", id, keyId), null);
    }

    /** Set default SSH key */
    public Map<String, Object> setDefaultSshKey(int id, int keyId) throws Exception {
        return http.post(String.format("/service/%s/sshkeys/%s/setdefault", id, keyId), null);
    }

    /** List volumes */
    public Map<String, Object> volumes(int id) throws Exception {
        return http.get(String.format("/service/%s/volumes", id));
    }

    /** Create volume */
    public Map<String, Object> createVolume(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/volumes", id), data);
    }

    /** Get volume types */
    public Map<String, Object> volumeTypes(int id) throws Exception {
        return http.get(String.format("/service/%s/volumes/types", id));
    }

    /** Get volume */
    public Map<String, Object> volume(int id, int volumeId) throws Exception {
        return http.get(String.format("/service/%s/volumes/%s", id, volumeId));
    }

    /** Delete volume */
    public Map<String, Object> deleteVolume(int id, int volumeId) throws Exception {
        return http.post(String.format("/service/%s/volumes/%s/delete", id, volumeId), null);
    }

    /** List clusters */
    public Map<String, Object> clusters(int id) throws Exception {
        return http.get(String.format("/service/%s/clusters", id));
    }

    /** Create cluster */
    public Map<String, Object> createCluster(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/clusters", id), data);
    }

    /** Get cluster types */
    public Map<String, Object> clusterTypes(int id) throws Exception {
        return http.get(String.format("/service/%s/clusters/types", id));
    }

    /** Get service cluster */
    public Map<String, Object> serviceCluster(int id) throws Exception {
        return http.get(String.format("/service/%s/cluster", id));
    }

    /** Get cluster */
    public Map<String, Object> cluster(int id, int clusterId) throws Exception {
        return http.get(String.format("/service/%s/clusters/%s", id, clusterId));
    }

    /** Delete cluster */
    public Map<String, Object> deleteCluster(int id, int clusterId) throws Exception {
        return http.post(String.format("/service/%s/clusters/%s/delete", id, clusterId), null);
    }

}
