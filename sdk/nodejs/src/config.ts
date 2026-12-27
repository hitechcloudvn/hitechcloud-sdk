/** Named base URL presets for the HiTechCloud User API. */
export const PRESETS = {
  production: "https://api.hitechcloud.vn/api",
  ote: "https://ote.hitechcloud.vn/api",
  legacy: "https://api.hitechcloud.vn/api",
  my: "https://api.hitechcloud.vn/api",
} as const;

export type PresetName = keyof typeof PRESETS;

export const PRODUCTION_URL = PRESETS.production;
export const OTE_URL = PRESETS.ote;
export const LEGACY_URL = PRESETS.legacy;

/** Environment variable holding the base URL or preset name. */
export const ENV_API_URL = "HITECHCLOUD_API_URL";
/** Environment variable holding a personal access token (`hbuat_...`) or JWT. */
export const ENV_TOKEN = "HITECHCLOUD_TOKEN";

/** Environment variable holding a refresh token from `POST /login`. */
export const ENV_REFRESH_TOKEN = "HITECHCLOUD_REFRESH_TOKEN";
/** Environment variables for email/password login (prefer a personal access token). */
export const ENV_USERNAME = "HITECHCLOUD_USERNAME";
export const ENV_PASSWORD = "HITECHCLOUD_PASSWORD";

type Env = Readonly<Record<string, string | undefined>>;

function processEnv(): Env {
  return typeof process !== "undefined" && process.env ? process.env : {};
}

function isPreset(value: string): value is PresetName {
  return Object.prototype.hasOwnProperty.call(PRESETS, value);
}

/**
 * Resolve the API base URL.
 *
 * Priority: explicit value, then `HITECHCLOUD_API_URL`, then the `production` preset.
 * A value may be a preset name (`production`, `ote`, `legacy`, `my`) or an absolute
 * http(s) URL. Trailing slashes are removed. Endpoint paths never carry an `/api`
 * prefix; every preset already includes it.
 */
export function resolveBaseUrl(value?: string, env: Env = processEnv()): string {
  const raw = (value ?? env[ENV_API_URL] ?? "production").trim();
  const key = raw.toLowerCase();
  if (isPreset(key)) {
    return PRESETS[key];
  }
  if (!/^https?:\/\//i.test(raw)) {
    throw new Error(
      `Invalid HiTechCloud base URL "${raw}": use a preset (production, ote, legacy) or an http(s) URL`,
    );
  }
  let url = raw;
  while (url.endsWith("/")) url = url.slice(0, -1);
  return url;
}

/** Read an option, falling back to an environment variable; blank values count as unset. */
export function fromEnv(value: string | undefined, name: string, env: Env = processEnv()): string | undefined {
  const candidate = value ?? env[name];
  return candidate !== undefined && candidate.trim() !== "" ? candidate.trim() : undefined;
}

/** Resolve the bearer token: explicit value, then `HITECHCLOUD_TOKEN`. */
export function resolveToken(value?: string, env: Env = processEnv()): string | undefined {
  return fromEnv(value, ENV_TOKEN, env);
}
