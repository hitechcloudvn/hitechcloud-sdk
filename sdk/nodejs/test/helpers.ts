import type { FetchLike } from "../src/http";

export interface Recorded {
  url: string;
  method: string;
  headers: Record<string, string>;
  body: unknown;
}

export interface MockReply {
  status?: number;
  body?: unknown;
  headers?: Record<string, string>;
  error?: Error;
}

/** A fetch mock that replays queued replies and records every request. */
export function mockFetch(replies: MockReply[]): { fetch: FetchLike; calls: Recorded[] } {
  const calls: Recorded[] = [];
  const queue = [...replies];
  const fetch: FetchLike = async (url, init) => {
    const headers = (init.headers ?? {}) as Record<string, string>;
    calls.push({
      url,
      method: init.method ?? "GET",
      headers,
      body: typeof init.body === "string" ? JSON.parse(init.body) : undefined,
    });
    const reply = queue.shift();
    if (!reply) throw new Error(`unexpected request ${url}`);
    if (reply.error) throw reply.error;
    const text = reply.body === undefined ? "" : JSON.stringify(reply.body);
    return new Response(text, { status: reply.status ?? 200, headers: reply.headers ?? {} });
  };
  return { fetch, calls };
}
