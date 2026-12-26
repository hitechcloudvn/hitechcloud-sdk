export type JsonPrimitive = string | number | boolean | null;
export type JsonValue = JsonPrimitive | JsonValue[] | { [key: string]: JsonValue };
export type JsonObject = { [key: string]: JsonValue };

/** Query string parameters. `undefined` and `null` values are omitted. */
export type QueryParams = Record<string, string | number | boolean | null | undefined>;

/** Identifier accepted in URL paths. */
export type PathParam = string | number;

export type HttpMethod = "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS";
