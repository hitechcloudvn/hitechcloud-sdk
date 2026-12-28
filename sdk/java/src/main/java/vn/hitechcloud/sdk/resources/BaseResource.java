package vn.hitechcloud.sdk.resources;

import vn.hitechcloud.sdk.EndpointNotAvailableException;
import vn.hitechcloud.sdk.HttpClient;
import java.util.HashMap;
import java.util.Map;

public class BaseResource {
    protected final HttpClient http;

    public BaseResource(HttpClient http) {
        this.http = http;
    }

    /** Throws {@link EndpointNotAvailableException}: the method's endpoint is not part of the User API. */
    protected static Map<String, Object> notAvailable(String method, String route, String hint) {
        throw new EndpointNotAvailableException(method + " is not available in the HiTechCloud User API (" + route + ")"
                + (hint == null || hint.isEmpty() ? "" : "; " + hint));
    }
}
