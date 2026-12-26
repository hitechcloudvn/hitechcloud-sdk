package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class BareMetal extends BaseResource {

    public BareMetal(HttpClient http) {
        super(http);
    }

    /** Get reinstall templates */
    public Map<String, Object> reinstallTemplates(int id) throws Exception {
        return http.get(String.format("/service/%s/reinstall/templates", id));
    }

    /** Cancel diagnostics */
    public Map<String, Object> cancelDiag(int id) throws Exception {
        return http.post(String.format("/service/%s/diag/cancel", id), null);
    }

    /** Get diag templates */
    public Map<String, Object> diagTemplates(int id) throws Exception {
        return http.get(String.format("/service/%s/diag/templates", id));
    }

    /** Get diagnostics */
    public Map<String, Object> diag(int id) throws Exception {
        return http.get(String.format("/service/%s/diag", id));
    }

    /** Run diagnostics */
    public Map<String, Object> runDiag(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/diag", id), data);
    }

    /** Get rescue templates */
    public Map<String, Object> rescueTemplates(int id) throws Exception {
        return http.get(String.format("/service/%s/rescue/templates", id));
    }

    /** Get rescue mode */
    public Map<String, Object> rescue(int id) throws Exception {
        return http.get(String.format("/service/%s/rescue", id));
    }

    /** Enter rescue mode */
    public Map<String, Object> enterRescue(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/rescue", id), data);
    }

    /** Cancel rescue mode */
    public Map<String, Object> cancelRescue(int id) throws Exception {
        return http.post(String.format("/service/%s/rescue/cancel", id), null);
    }

    /** Get server info */
    public Map<String, Object> info(int id) throws Exception {
        return http.get(String.format("/service/%s/info", id));
    }

    /** Set hostname */
    public Map<String, Object> setHostname(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/hostname", id), data);
    }

    /** Get IPs */
    public Map<String, Object> ips(int id) throws Exception {
        return http.get(String.format("/service/%s/ips", id));
    }

    /** Add IP */
    public Map<String, Object> addIp(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/ips", id), data);
    }

    /** Get VLANs */
    public Map<String, Object> vlans(int id) throws Exception {
        return http.get(String.format("/service/%s/vlans", id));
    }

    /** Get IP */
    public Map<String, Object> ip(int id, String ip) throws Exception {
        return http.get(String.format("/service/%s/ips/%s", id, ip));
    }

    /** Update IP */
    public Map<String, Object> updateIp(int id, String ip, Map<String, Object> data) throws Exception {
        return http.put(String.format("/service/%s/ips/%s", id, ip), data);
    }

    /** Get reinstall info */
    public Map<String, Object> reinstall(int id) throws Exception {
        return http.get(String.format("/service/%s/reinstall", id));
    }

    /** Reinstall */
    public Map<String, Object> doReinstall(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/reinstall", id), data);
    }

    /** Get status */
    public Map<String, Object> status(int id) throws Exception {
        return http.get(String.format("/service/%s/status", id));
    }

    /** Power action */
    public Map<String, Object> power(int id, String action, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/power/%s", id, action), data);
    }

    /** Get server stock */
    public Map<String, Object> serverStock() throws Exception {
        return http.get("/serverstock");
    }

}
