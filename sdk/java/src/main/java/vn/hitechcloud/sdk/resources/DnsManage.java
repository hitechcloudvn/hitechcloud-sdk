package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class DnsManage extends BaseResource {

    public DnsManage(HttpClient http) {
        super(http);
    }

    /** Register DNS */
    public Map<String, Object> registerDns(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/domain/%s/reg", id), data);
    }

    /** Get DNS records */
    public Map<String, Object> dnsRecords(int id) throws Exception {
        return http.get(String.format("/domain/%s/dns", id));
    }

    /** Create DNS record */
    public Map<String, Object> createDnsRecord(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/domain/%s/dns", id), data);
    }

    /** Update DNS record */
    public Map<String, Object> updateDnsRecord(int id, int index, Map<String, Object> data) throws Exception {
        return http.put(String.format("/domain/%s/dns/%s", id, index), data);
    }

    /** Delete DNS record */
    public Map<String, Object> deleteDnsRecord(int id, int index) throws Exception {
        return http.delete(String.format("/domain/%s/dns/%s", id, index));
    }

    /** Get DNS types */
    public Map<String, Object> dnsTypes(int id) throws Exception {
        return http.get(String.format("/domain/%s/dns/types", id));
    }

    /** Get DNSSEC flags */
    public Map<String, Object> dnssecFlags(int id) throws Exception {
        return http.get(String.format("/domain/%s/dnssec/flags", id));
    }

    /** Get DNSSEC */
    public Map<String, Object> dnssec(int id) throws Exception {
        return http.get(String.format("/domain/%s/dnssec", id));
    }

    /** Create DNSSEC */
    public Map<String, Object> createDnssec(int id, Map<String, Object> data) throws Exception {
        return http.put(String.format("/domain/%s/dnssec", id), data);
    }

    /** Delete DNSSEC */
    public Map<String, Object> deleteDnssec(int id, String key) throws Exception {
        if (key == null || key.isEmpty()) throw new IllegalArgumentException("deleteDnssec needs the DNSSEC key (DELETE domain/{id}/dnssec/{key})");
        return http.delete(String.format("/domain/%s/dnssec/%s", id, java.net.URLEncoder.encode(key, "UTF-8").replace("+", "%20")));
    }

    /**
     * @deprecated the User API deletes one DNSSEC key at a time: use {@link #deleteDnssec(int, String)}.
     * Always throws IllegalArgumentException.
     */
    @Deprecated
    public Map<String, Object> deleteDnssec(int id) throws Exception {
        return deleteDnssec(id, null);
    }

}
