package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class Pmg extends BaseResource {

    public Pmg(HttpClient http) {
        super(http);
    }

    /** Get config */
    public Map<String, Object> config(int id) throws Exception {
        return http.get(String.format("/service/%s/htcpmg/config", id));
    }

    /** Add domain */
    public Map<String, Object> addDomain(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/htcpmg/domains", id), data);
    }

    /** Add transport */
    public Map<String, Object> addTransport(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/htcpmg/transport", id), data);
    }

    /** Get stats */
    public Map<String, Object> stats(int id) throws Exception {
        return http.get(String.format("/service/%s/htcpmg/stats", id));
    }

}
