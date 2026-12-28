package vn.hitechcloud.sdk;

/**
 * Thrown without any HTTP request by SDK methods whose endpoint is not part of the HiTechCloud User API
 * (openapi.json). Kept so code compiled against older SDK versions fails with a clear message instead of a 404.
 */
public class EndpointNotAvailableException extends HiTechCloudException {
    public EndpointNotAvailableException(String message) {
        super(message, 0, null);
    }
}
