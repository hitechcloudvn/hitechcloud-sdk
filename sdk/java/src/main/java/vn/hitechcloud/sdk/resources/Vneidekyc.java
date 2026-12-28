package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class Vneidekyc extends BaseResource {

    public Vneidekyc(HttpClient http) {
        super(http);
    }

    /** Create eKYC session @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> ekycSession() throws Exception {
        return notAvailable("Vneidekyc.ekycSession", "GET vneidekyc/ekyc/session", "use the client area");
    }

    /** Get session @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> getSession(String sessionHash) throws Exception {
        return notAvailable("Vneidekyc.getSession", "GET vneidekyc/ekyc/session/{id}", "use the client area");
    }

    /** List sessions @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> listSessions(int clientId) throws Exception {
        return notAvailable("Vneidekyc.listSessions", "GET vneidekyc/ekyc/list/{id}", "use the client area");
    }

    /** Upload document @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> upload(String sessionHash, Map<String, Object> data) throws Exception {
        return notAvailable("Vneidekyc.upload", "POST vneidekyc/ekyc/{id}/upload", "use the client area");
    }

    /** Submit @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> submit(String sessionHash) throws Exception {
        return notAvailable("Vneidekyc.submit", "POST vneidekyc/ekyc/{id}/submit", "use the client area");
    }

    /** Cancel @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> cancel(String sessionHash) throws Exception {
        return notAvailable("Vneidekyc.cancel", "POST vneidekyc/ekyc/{id}/cancel", "use the client area");
    }

    /** Accept @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> accept(String sessionHash) throws Exception {
        return notAvailable("Vneidekyc.accept", "POST vneidekyc/ekyc/{id}/accept", "use the client area");
    }

    /** Reject @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> reject(String sessionHash) throws Exception {
        return notAvailable("Vneidekyc.reject", "POST vneidekyc/ekyc/{id}/reject", "use the client area");
    }

    /** Org lookup @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> orgLookup(Map<String, Object> data) throws Exception {
        return notAvailable("Vneidekyc.orgLookup", "POST vneidekyc/org/lookup", "use the client area");
    }

    /** Start org verification @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> orgStart(Map<String, Object> data) throws Exception {
        return notAvailable("Vneidekyc.orgStart", "POST vneidekyc/org/start", "use the client area");
    }

    /** Get org session @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> orgSession(String orgHash) throws Exception {
        return notAvailable("Vneidekyc.orgSession", "GET vneidekyc/org/{id}", "use the client area");
    }

    /** Accept org @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> orgAccept(String orgHash) throws Exception {
        return notAvailable("Vneidekyc.orgAccept", "POST vneidekyc/org/{id}/accept", "use the client area");
    }

    /** Reject org @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> orgReject(String orgHash) throws Exception {
        return notAvailable("Vneidekyc.orgReject", "POST vneidekyc/org/{id}/reject", "use the client area");
    }

    /** Upload PDF @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> pdfUpload(Map<String, Object> data) throws Exception {
        return notAvailable("Vneidekyc.pdfUpload", "POST vneidekyc/pdf/upload", "use the client area");
    }

    /** Get PDF status @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> pdfStatus(String pdfHash) throws Exception {
        return notAvailable("Vneidekyc.pdfStatus", "GET vneidekyc/pdf/{id}", "use the client area");
    }

    /** Get client status @deprecated not available in the HiTechCloud User API; always throws EndpointNotAvailableException. */
    @Deprecated
    public Map<String, Object> clientStatus(int clientId) throws Exception {
        return notAvailable("Vneidekyc.clientStatus", "GET vneidekyc/client/{id}/status", "use the client area");
    }

}
