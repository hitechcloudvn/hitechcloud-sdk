namespace HiTechCloud.SDK;

public class HiTechCloudException : Exception
{
    public int StatusCode { get; }
    public new object? Data { get; }

    public HiTechCloudException(string message, int statusCode = 0, object? data = null)
        : base(message)
    {
        StatusCode = statusCode;
        Data = data;
    }
}

public class AuthenticationException : HiTechCloudException
{
    public AuthenticationException(string message, int statusCode, object? data)
        : base(message, statusCode, data) { }
}

public class AuthorizationException : HiTechCloudException
{
    public AuthorizationException(string message, int statusCode, object? data)
        : base(message, statusCode, data) { }
}

public class NotFoundException : HiTechCloudException
{
    public NotFoundException(string message, int statusCode, object? data)
        : base(message, statusCode, data) { }
}

public class RateLimitException : HiTechCloudException
{
    public int RetryAfter { get; }

    public RateLimitException(string message, int statusCode, object? data, int retryAfter = 60)
        : base(message, statusCode, data)
    {
        RetryAfter = retryAfter;
    }
}

public class ValidationException : HiTechCloudException
{
    public ValidationException(string message, int statusCode, object? data)
        : base(message, statusCode, data) { }
}

public class ServerException : HiTechCloudException
{
    public ServerException(string message, int statusCode, object? data)
        : base(message, statusCode, data) { }
}

/// <summary>The server asked for a second factor and no code was supplied; Data holds the challenge.</summary>
public class TwoFactorRequiredException : AuthenticationException
{
    public TwoFactorRequiredException(string message, int statusCode, object? data)
        : base(message, statusCode, data) { }
}

/// <summary>
/// Raised without any HTTP request by SDK methods whose endpoint is not part of the HiTechCloud User API
/// (openapi.json). The methods are kept so older code fails with a clear message instead of a 404.
/// </summary>
public class EndpointNotAvailableException : HiTechCloudException
{
    public EndpointNotAvailableException(string message) : base(message) { }
}
