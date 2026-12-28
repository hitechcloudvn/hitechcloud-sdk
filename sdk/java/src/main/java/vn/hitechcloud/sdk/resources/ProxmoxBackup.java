package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class ProxmoxBackup extends BaseResource {

    public ProxmoxBackup(HttpClient http) {
        super(http);
    }

    /** Get PBS info @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> pbs(int id) throws Exception {
        return notAvailable("ProxmoxBackup.pbs", "GET service/{id}/pbs", "use the client area");
    }

    /** Get credentials @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> credentials(int id) throws Exception {
        return notAvailable("ProxmoxBackup.credentials", "GET service/{id}/pbs/credentials", "use the client area");
    }

    /** Get usage @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> usage(int id) throws Exception {
        return notAvailable("ProxmoxBackup.usage", "GET service/{id}/pbs/usage", "use the client area");
    }

    /** Get metrics @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> metrics(int id) throws Exception {
        return notAvailable("ProxmoxBackup.metrics", "GET service/{id}/pbs/metrics", "use the client area");
    }

    /** Get snapshots @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> snapshots(int id) throws Exception {
        return notAvailable("ProxmoxBackup.snapshots", "GET service/{id}/pbs/snapshots", "use the client area");
    }

    /** Get groups @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> groups(int id) throws Exception {
        return notAvailable("ProxmoxBackup.groups", "GET service/{id}/pbs/groups", "use the client area");
    }

    /** Change password @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> changePassword(int id, Map<String, Object> data) throws Exception {
        return notAvailable("ProxmoxBackup.changePassword", "POST service/{id}/pbs/password", "use the client area");
    }

    /** Create token @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> createToken(int id, Map<String, Object> data) throws Exception {
        return notAvailable("ProxmoxBackup.createToken", "POST service/{id}/pbs/token", "use the client area");
    }

    /** Delete token @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> deleteToken(int id) throws Exception {
        return notAvailable("ProxmoxBackup.deleteToken", "DELETE service/{id}/pbs/token", "use the client area");
    }

}
