package vn.hitechcloud.sdk.resources;

import java.util.Map;
import vn.hitechcloud.sdk.HttpClient;

public class UrlShortener extends BaseResource {

    public UrlShortener(HttpClient http) {
        super(http);
    }

    /** Shorten URL */
    public Map<String, Object> shorten(Map<String, Object> data) throws Exception {
        return http.post("/url-shortener/shorten", data);
    }

    /** List links */
    public Map<String, Object> links() throws Exception {
        return http.get("/url-shortener/links");
    }

    /** Get config */
    public Map<String, Object> config() throws Exception {
        return http.get("/url-shortener/config");
    }

    /** Get stats */
    public Map<String, Object> stats() throws Exception {
        return http.get("/url-shortener/stats");
    }

    /** Get link */
    public Map<String, Object> link(int id) throws Exception {
        return http.get(String.format("/url-shortener/links/%s", id));
    }

    /** Delete link */
    public Map<String, Object> deleteLink(int id) throws Exception {
        return http.delete(String.format("/url-shortener/links/%s", id));
    }

}
