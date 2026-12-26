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

    /** Add VM IP */
    public Map<String, Object> addVmIp(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/ips", id, vmid), data);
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

    /** Get disk usage */
    public Map<String, Object> diskUsage(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/usage/disk", id, vmid));
    }

    /** Get storage */
    public Map<String, Object> storage(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/storage", id, vmid));
    }

    /** Update storage */
    public Map<String, Object> updateStorage(int id, int vmid, int diskid, Map<String, Object> data) throws Exception {
        return http.put(String.format("/service/%s/vms/%s/storage/%s", id, vmid, diskid), data);
    }

    /** List images */
    public Map<String, Object> images(int id) throws Exception {
        return http.get(String.format("/service/%s/images", id));
    }

    /** Create image */
    public Map<String, Object> createImage(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/images", id), data);
    }

    /** Get interface IPs */
    public Map<String, Object> interfaceIps(int id, int vmid, String iface) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/interfaces/%s/ips", id, vmid, iface));
    }

    /** Delete VM IP */
    public Map<String, Object> deleteVmIp(int id, int vmid, int ipid) throws Exception {
        return http.delete(String.format("/service/%s/vms/%s/ips/%s", id, vmid, ipid));
    }

    /** Get VM rDNS */
    public Map<String, Object> vmRdns(int id, int vmid) throws Exception {
        return http.get(String.format("/service/%s/vms/%s/rdns", id, vmid));
    }

    /** Set VM rDNS */
    public Map<String, Object> setVmRdns(int id, int vmid, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/rdns", id, vmid), data);
    }

    /** Rebuild network */
    public Map<String, Object> rebuildNetwork(int id, int vmid) throws Exception {
        return http.post(String.format("/service/%s/vms/%s/rebuild_network", id, vmid), null);
    }

}
