<?php

declare(strict_types=1);

namespace HiTechCloud\SDK;

/** Base URL presets and environment variable names. */
final class Config
{
    public const PRESETS = [
        'production' => 'https://api.hitechcloud.vn/api',
        'ote' => 'https://ote.hitechcloud.vn/api',
        'legacy' => 'https://api.hitechcloud.vn/api',
        'my' => 'https://api.hitechcloud.vn/api',
    ];

    public const ENV_API_URL = 'HITECHCLOUD_API_URL';
    public const ENV_TOKEN = 'HITECHCLOUD_TOKEN';
    public const ENV_REFRESH_TOKEN = 'HITECHCLOUD_REFRESH_TOKEN';
    public const ENV_USERNAME = 'HITECHCLOUD_USERNAME';
    public const ENV_PASSWORD = 'HITECHCLOUD_PASSWORD';

    /**
     * Resolve a preset name or URL. Null falls back to HITECHCLOUD_API_URL, then production.
     * Endpoint paths carry no /api prefix; every preset includes it.
     */
    public static function resolveBaseUrl(?string $value = null): string
    {
        $raw = trim($value ?? (self::env(self::ENV_API_URL) ?? 'production'));
        $key = strtolower($raw);
        if (isset(self::PRESETS[$key])) {
            return self::PRESETS[$key];
        }
        if (!preg_match('#^https?://#i', $raw)) {
            throw new \InvalidArgumentException(
                "Invalid HiTechCloud base URL \"{$raw}\": use a preset (production, ote, legacy) or an http(s) URL"
            );
        }
        return rtrim($raw, '/');
    }

    /** Read an environment variable; empty counts as unset. */
    public static function env(string $name): ?string
    {
        $value = getenv($name);
        if ($value === false || trim($value) === '') {
            return null;
        }
        return $value;
    }
}
