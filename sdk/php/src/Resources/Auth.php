<?php

declare(strict_types=1);

namespace HiTechCloud\SDK\Resources;

/**
 * Account Authentication endpoints. Prefer HiTechCloud::login() / logout(),
 * which also store or clear tokens.
 */
class Auth extends BaseResource
{
    /**
     * POST /login - log in and store the token pair.
     *
     * @return array<mixed>
     */
    public function login(string $email, string $password, ?string $code = null): array
    {
        return $this->http->login($email, $password, $code);
    }

    /** @return array<mixed> POST /logout */
    public function logout(): array
    {
        return $this->http->post('/logout');
    }

    /** @return array<mixed> POST /token using the stored refresh token */
    public function refreshToken(): array
    {
        return $this->http->refresh();
    }

    /** @return array<mixed> POST /revoke */
    public function revokeToken(): array
    {
        return $this->http->post('/revoke');
    }

    /** @return array<mixed> POST /passwordreset */
    public function passwordReset(string $email): array
    {
        return $this->http::unwrap($this->http->send('POST', '/passwordreset', ['email' => $email], [], false));
    }

    /**
     * POST /signup
     *
     * @param array<string, mixed> $extra company, phone, address, ...
     * @return array<mixed>
     */
    public function signup(string $email, string $password, string $firstName, string $lastName, array $extra = []): array
    {
        $body = ['email' => $email, 'password' => $password, 'first_name' => $firstName, 'last_name' => $lastName] + $extra;
        return $this->http::unwrap($this->http->send('POST', '/signup', $body, [], false));
    }
}
