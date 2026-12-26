package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class Vneidekyc extends BaseResource {

    public Vneidekyc(HttpClient http) {
        super(http);
    }

    /** Create eKYC session */
    public Map<String, Object> ekycSession() throws Exception {
        return http.get("/vneidekyc/ekyc/session");
    }

    /** Get session */
    public Map<String, Object> getSession(String sessionHash) throws Exception {
        return http.get(String.format("/vneidekyc/ekyc/session/%s", sessionHash));
    }

    /** List sessions */
    public Map<String, Object> listSessions(int clientId) throws Exception {
        return http.get(String.format("/vneidekyc/ekyc/list/%s", clientId));
    }

    /** Upload document */
    public Map<String, Object> upload(String sessionHash, Map<String, Object> data) throws Exception {
        return http.post(String.format("/vneidekyc/ekyc/%s/upload", sessionHash), data);
    }

    /** Submit */
    public Map<String, Object> submit(String sessionHash) throws Exception {
        return http.post(String.format("/vneidekyc/ekyc/%s/submit", sessionHash), null);
    }

    /** Cancel */
    public Map<String, Object> cancel(String sessionHash) throws Exception {
        return http.post(String.format("/vneidekyc/ekyc/%s/cancel", sessionHash), null);
    }

    /** Accept */
    public Map<String, Object> accept(String sessionHash) throws Exception {
        return http.post(String.format("/vneidekyc/ekyc/%s/accept", sessionHash), null);
    }

    /** Reject */
    public Map<String, Object> reject(String sessionHash) throws Exception {
        return http.post(String.format("/vneidekyc/ekyc/%s/reject", sessionHash), null);
    }

    /** Org lookup */
    public Map<String, Object> orgLookup(Map<String, Object> data) throws Exception {
        return http.post("/vneidekyc/org/lookup", data);
    }

    /** Start org verification */
    public Map<String, Object> orgStart(Map<String, Object> data) throws Exception {
        return http.post("/vneidekyc/org/start", data);
    }

    /** Get org session */
    public Map<String, Object> orgSession(String orgHash) throws Exception {
        return http.get(String.format("/vneidekyc/org/%s", orgHash));
    }

    /** Accept org */
    public Map<String, Object> orgAccept(String orgHash) throws Exception {
        return http.post(String.format("/vneidekyc/org/%s/accept", orgHash), null);
    }

    /** Reject org */
    public Map<String, Object> orgReject(String orgHash) throws Exception {
        return http.post(String.format("/vneidekyc/org/%s/reject", orgHash), null);
    }

    /** Upload PDF */
    public Map<String, Object> pdfUpload(Map<String, Object> data) throws Exception {
        return http.post("/vneidekyc/pdf/upload", data);
    }

    /** Get PDF status */
    public Map<String, Object> pdfStatus(String pdfHash) throws Exception {
        return http.get(String.format("/vneidekyc/pdf/%s", pdfHash));
    }

    /** Get client status */
    public Map<String, Object> clientStatus(int clientId) throws Exception {
        return http.get(String.format("/vneidekyc/client/%s/status", clientId));
    }

}
