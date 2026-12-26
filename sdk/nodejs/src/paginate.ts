import type { Transport } from "./session";
import type { JsonObject, JsonValue, QueryParams } from "./types";

export interface PaginateOptions {
  /** Response key holding the item array, e.g. `tickets`, `invoices`, `services`. */
  itemsKey: string;
  query?: QueryParams;
  /** First page number. The User API counts pages from 0. Default 0. */
  startPage?: number;
  /** Page size sent as `perpage` when set. */
  perPage?: number;
  /** Safety limit on the number of pages fetched. Default 100. */
  maxPages?: number;
}

/**
 * Iterate over every item of a paged list endpoint (`?page=N&perpage=M`, pages counted
 * from 0), e.g. `GET /tickets` which returns `{ tickets: [...], page: { current, total } }`.
 * Stops after the last page reported by `page.total`, on an empty page, on a page that
 * repeats the previous one (endpoint without paging) or after `maxPages`.
 */
export async function* paginate(
  transport: Transport,
  path: string,
  options: PaginateOptions,
): AsyncGenerator<JsonValue, void, undefined> {
  const { itemsKey, startPage = 0, perPage, maxPages = 100 } = options;
  let previous: string | undefined;
  for (let i = 0; i < maxPages; i++) {
    const query: QueryParams = { ...options.query, page: startPage + i };
    if (perPage !== undefined) query.perpage = perPage;
    const result = await transport.request<JsonObject>("GET", path, { query });
    const items = result[itemsKey];
    if (!Array.isArray(items) || items.length === 0) return;
    const fingerprint = JSON.stringify(items);
    if (fingerprint === previous) return;
    previous = fingerprint;
    yield* items;
    if (perPage !== undefined && items.length < perPage) return;
    const page = result.page;
    if (page && typeof page === "object" && !Array.isArray(page) && typeof page.total === "number") {
      const current = typeof page.current === "number" ? page.current : startPage + i;
      if (current + 1 >= page.total) return;
    }
  }
}
