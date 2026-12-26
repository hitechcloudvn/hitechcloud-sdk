package vn.hitechcloud.sdk;

/** The server asked for a second factor and no code was supplied; getData() holds the challenge. */
public class TwoFactorRequiredException extends AuthenticationException {
    public TwoFactorRequiredException(String message, int statusCode, Object data) {
        super(message, statusCode, data);
    }
}
