package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class ProxmoxBackup extends BaseResource {

    public ProxmoxBackup(HttpClient http) {
        super(http);
    }

    /** Get PBS info */
    public Map<String, Object> pbs(int id) throws Exception {
        return http.get(String.format("/service/%s/pbs", id));
    }

    /** Get credentials */
    public Map<String, Object> credentials(int id) throws Exception {
        return http.get(String.format("/service/%s/pbs/credentials", id));
    }

    /** Get usage */
    public Map<String, Object> usage(int id) throws Exception {
        return http.get(String.format("/service/%s/pbs/usage", id));
    }

    /** Get metrics */
    public Map<String, Object> metrics(int id) throws Exception {
        return http.get(String.format("/service/%s/pbs/metrics", id));
    }

    /** Get snapshots */
    public Map<String, Object> snapshots(int id) throws Exception {
        return http.get(String.format("/service/%s/pbs/snapshots", id));
    }

    /** Get groups */
    public Map<String, Object> groups(int id) throws Exception {
        return http.get(String.format("/service/%s/pbs/groups", id));
    }

    /** Change password */
    public Map<String, Object> changePassword(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/pbs/password", id), data);
    }

    /** Create token */
    public Map<String, Object> createToken(int id, Map<String, Object> data) throws Exception {
        return http.post(String.format("/service/%s/pbs/token", id), data);
    }

    /** Delete token */
    public Map<String, Object> deleteToken(int id) throws Exception {
        return http.delete(String.format("/service/%s/pbs/token", id));
    }

}
