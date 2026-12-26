package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class CloudVm extends BaseResource {

    public CloudVm(HttpClient http) {
        super(http);
    }

    /** Get upgrade options */
    public Map<String, Object> upgrade(int id) throws Exception {
        return http.get(String.format("/service/%s/upgrade", id));
    }

    /** Upgrade */
    public Map<String, Object> doUpgrade(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/upgrade", id), data);
    }

    /** Get resources */
    public Map<String, Object> resources(int id) throws Exception {
        return http.get(String.format("/service/%s/resources", id));
    }

    /** Get template */
    public Map<String, Object> template(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/templates/%s", id, vmid));
    }

    /** Get memory usage */
    public Map<String, Object> memoryUsage(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/usage/memory", id, vmid));
    }

    /** Get VM images */
    public Map<String, Object> vmImages(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/images", id, vmid));
    }

    /** Create VM image */
    public Map<String, Object> createVmImage(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/images", id, vmid), data);
    }

    /** Set boot order */
    public Map<String, Object> bootOrder(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/boot", id, vmid), data);
    }

    /** Toggle TUN/TAP */
    public Map<String, Object> tuntap(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/tuntap", id, vmid), data);
    }

}
