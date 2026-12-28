<?php

namespace HiTechCloud\SDK\Resources;

use HiTechCloud\SDK\EndpointNotAvailableException;
use HiTechCloud\SDK\HttpClient;

class BaseResource
{
    protected HttpClient $http;

    public function __construct(HttpClient $http)
    {
        $this->http = $http;
    }

    /**
     * The method's endpoint is not part of the HiTechCloud User API: throw without sending a request.
     *
     * @throws EndpointNotAvailableException always
     */
    protected function notAvailable(string $method, string $route, string $hint): array
    {
        throw new EndpointNotAvailableException($method . ' is not available in the HiTechCloud User API (' . $route . '); ' . $hint);
    }
}
