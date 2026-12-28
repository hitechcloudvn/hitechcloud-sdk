<?php

declare(strict_types=1);

namespace HiTechCloud\SDK;

/** Base exception. getCode() / getStatusCode() is the HTTP status, or 0 without a response. */
class HiTechCloudException extends \Exception
{
    /** @var mixed */
    protected $data;

    /** @var array<string, string> */
    protected array $headers;

    /**
     * @param mixed $data decoded response body
     * @param array<string, string> $headers lower-case response headers
     */
    public function __construct(string $message = '', int $code = 0, $data = null, array $headers = [], ?\Throwable $previous = null)
    {
        parent::__construct($message, $code, $previous);
        $this->data = $data;
        $this->headers = $headers;
    }

    /** @return mixed decoded response body */
    public function getData()
    {
        return $this->data;
    }

    /** @return mixed decoded response body */
    public function getBody()
    {
        return $this->data;
    }

    public function getStatusCode(): int
    {
        return $this->getCode();
    }

    /** @return array<string, string> */
    public function getHeaders(): array
    {
        return $this->headers;
    }
}

class AuthenticationException extends HiTechCloudException
{
    /** @param mixed $data */
    public function __construct(string $message = 'Authentication failed', $data = null, int $code = 401, array $headers = [])
    {
        parent::__construct($message, $code, $data, $headers);
    }
}

class TwoFactorRequiredException extends AuthenticationException
{
}

class AuthorizationException extends HiTechCloudException
{
    /** @param mixed $data */
    public function __construct(string $message = 'Access denied', $data = null, array $headers = [])
    {
        parent::__construct($message, 403, $data, $headers);
    }
}

class NotFoundException extends HiTechCloudException
{
    /** @param mixed $data */
    public function __construct(string $message = 'Resource not found', $data = null, array $headers = [])
    {
        parent::__construct($message, 404, $data, $headers);
    }
}

class RateLimitException extends HiTechCloudException
{
    protected ?int $retryAfter;

    /** @param mixed $data */
    public function __construct(string $message = 'Rate limit exceeded', ?int $retryAfter = null, $data = null, array $headers = [])
    {
        parent::__construct($message, 429, $data, $headers);
        $this->retryAfter = $retryAfter;
    }

    /** Seconds to wait before retrying, or null when unknown. */
    public function getRetryAfter(): ?int
    {
        return $this->retryAfter;
    }
}

class ValidationException extends HiTechCloudException
{
    /** @param mixed $data */
    public function __construct(string $message = 'Validation error', $data = null, int $code = 422, array $headers = [])
    {
        parent::__construct($message, $code, $data, $headers);
    }
}

class ServerException extends HiTechCloudException
{
    /** @param mixed $data */
    public function __construct(string $message = 'Server error', int $code = 500, $data = null, array $headers = [])
    {
        parent::__construct($message, $code, $data, $headers);
    }
}

/** No response was received (connection failure or timeout). */
class NetworkException extends HiTechCloudException
{
}

/**
 * Thrown without any HTTP request by SDK methods whose endpoint is not part of the HiTechCloud User API
 * (openapi.json). The methods are kept so older code fails with a clear message instead of a 404.
 */
class EndpointNotAvailableException extends HiTechCloudException
{
}
