package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class CloudInstance extends BaseResource {

    public CloudInstance(HttpClient http) {
        super(http);
    }

    /** List VMs */
    public Map<String, Object> vms(int id) throws Exception {
        return http.get(String.format("/service/%s/vms", id));
    }

    /** Create VM */
    public Map<String, Object> createVm(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms", id), data);
    }

    /** Get VM */
    public Map<String, Object> vm(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s", id, vmid));
    }

    /** Delete VM */
    public Map<String, Object> deleteVm(int id, int vmid) throws Exception {
        return http.delete(String.format("/service/%s/vms/%s", id, vmid));
    }

    /** Update VM */
    public Map<String, Object> updateVm(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.put(String.format("/service/%s/vms/%s", id, vmid), data);
    }

    /** Stop VM */
    public Map<String, Object> stopVm(int id, int vmid) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/stop", id, vmid), null);
    }

    /** Start VM */
    public Map<String, Object> startVm(int id, int vmid) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/start", id, vmid), null);
    }

    /** Reboot VM */
    public Map<String, Object> rebootVm(int id, int vmid) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/reboot", id, vmid), null);
    }

    /** Reset password */
    public Map<String, Object> resetPassword(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/resetpwd", id, vmid), data);
    }

    /** Rebuild VM */
    public Map<String, Object> rebuildVm(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/rebuild", id, vmid), data);
    }

    /** Get VM IPs */
    public Map<String, Object> vmIps(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/ips", id, vmid));
    }

    /** Add VM IP @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> addVmIp(int id, int vmid, Map<String, Object> data) throws Exception {
        return notAvailable("CloudInstance.addVmIp", "POST service/{id}/vms/{vmid}/ips", "IPs are listed with CloudInstance.vmIps; add/remove them in the client area");
    }

    /** Get VM interfaces */
    public Map<String, Object> vmInterfaces(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/interfaces", id, vmid));
    }

    /** Get CPU usage */
    public Map<String, Object> cpuUsage(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/usage/cpu", id, vmid));
    }

    /** Get network usage */
    public Map<String, Object> netUsage(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/usage/net", id, vmid));
    }

    /** Get disk usage @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> diskUsage(int id, int vmid) throws Exception {
        return notAvailable("CloudInstance.diskUsage", "GET service/{id}/vms/{vmid}/usage/disk", "use the client area");
    }

    /** Get storage @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> storage(int id, int vmid) throws Exception {
        return notAvailable("CloudInstance.storage", "GET service/{id}/vms/{vmid}/storage", "use the client area");
    }

    /** Update storage @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> updateStorage(int id, int vmid, int diskid, Map<String, Object> data) throws Exception {
        return notAvailable("CloudInstance.updateStorage", "PUT service/{id}/vms/{vmid}/storage/{disk_id}", "use the client area");
    }

    /** List images @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> images(int id) throws Exception {
        return notAvailable("CloudInstance.images", "GET service/{id}/images", "use the client area");
    }

    /** Create image @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> createImage(int id, Map<String, Object> data) throws Exception {
        return notAvailable("CloudInstance.createImage", "POST service/{id}/images", "use the client area");
    }

    /** Get interface IPs */
    public Map<String, Object> interfaceIps(int id, int vmid, String iface) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/ips", id, vmid), java.util.Collections.singletonMap("iface", iface));
    }

    /** Delete VM IP @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> deleteVmIp(int id, int vmid, int ipid) throws Exception {
        return notAvailable("CloudInstance.deleteVmIp", "DELETE service/{id}/vms/{vmid}/ips/{ip_id}", "IPs are listed with CloudInstance.vmIps; add/remove them in the client area");
    }

    /** Get VM rDNS @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> vmRdns(int id, int vmid) throws Exception {
        return notAvailable("CloudInstance.vmRdns", "GET service/{id}/vms/{vmid}/rdns", "use NetworkServices.rdns/setRdns (service/{id}/rdns)");
    }

    /** Set VM rDNS @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> setVmRdns(int id, int vmid, Map<String, Object> data) throws Exception {
        return notAvailable("CloudInstance.setVmRdns", "POST service/{id}/vms/{vmid}/rdns", "use NetworkServices.rdns/setRdns (service/{id}/rdns)");
    }

    /** Rebuild network @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> rebuildNetwork(int id, int vmid) throws Exception {
        return notAvailable("CloudInstance.rebuildNetwork", "POST service/{id}/vms/{vmid}/rebuild_network", "use the client area");
    }

}
