package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class Ipam extends BaseResource {

    public Ipam(HttpClient http) {
        super(http);
    }

    /** Get IPs */
    public Map<String, Object> ips(int id) throws Exception {
        return http.get(String.format("/service/%s/htcipam/ips", id));
    }

    /** Get subnets */
    public Map<String, Object> subnets(int id) throws Exception {
        return http.get(String.format("/service/%s/htcipam/subnets", id));
    }

    /** Get rDNS */
    public Map<String, Object> rdns(int id) throws Exception {
        return http.get(String.format("/service/%s/htcipam/rdns", id));
    }

    /** Set rDNS */
    public Map<String, Object> setRdns(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/htcipam/rdns", id), data);
    }

}
