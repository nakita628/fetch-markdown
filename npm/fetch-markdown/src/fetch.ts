import type { IncomingHttpHeaders } from "node:http";

import { messageOf, type Result } from "./result.ts";

// `fetch` takes 50 milliseconds longer to load and connect than `node:https` does, on a command
// that is over in 100. This is the part of it a command needs.

const MAX_REDIRECTS = 20;
const TIMEOUT_SECONDS = 30;

type Answer = {
  readonly status: number;
  readonly statusText: string;
  readonly headers: IncomingHttpHeaders;
  readonly body: Buffer;
};

async function request(url: URL): Promise<Answer> {
  const { get } = await (url.protocol === "https:" ? import("node:https") : import("node:http"));
  const { promise, resolve, reject } = Promise.withResolvers<Answer>();
  const headers = { accept: "*/*", "accept-encoding": "br, gzip", "user-agent": "node" };
  const sent = get(url, { headers, timeout: TIMEOUT_SECONDS * 1000 }, (response) => {
    const chunks: Buffer[] = [];
    response.on("data", (chunk: Buffer) => {
      chunks.push(chunk);
    });
    response.on("error", (cause) => {
      reject(new Error(`${url.host} closed the connection too early`, { cause }));
    });
    response.on("end", () => {
      resolve({
        status: response.statusCode ?? 0,
        statusText: response.statusMessage ?? "",
        headers: response.headers,
        body: Buffer.concat(chunks),
      });
    });
  });
  sent.on("error", reject);
  sent.on("timeout", () => {
    sent.destroy(new Error(`${url.host} did not answer for ${TIMEOUT_SECONDS} seconds`));
  });
  return promise;
}

async function decompress(body: Buffer, encoding: string | undefined): Promise<Buffer> {
  if (encoding === undefined || encoding === "identity") {
    return body;
  }
  const { brotliDecompressSync, gunzipSync } = await import("node:zlib");
  switch (encoding.toLowerCase()) {
    case "br":
      return brotliDecompressSync(body);
    case "gzip":
    case "x-gzip":
      return gunzipSync(body);
    default:
      throw new Error(`Unknown content encoding: ${encoding}`);
  }
}

async function follow(url: URL, redirects: number): Promise<Answer> {
  const answer = await request(url);
  const { location } = answer.headers;
  if (![301, 302, 303, 307, 308].includes(answer.status) || location === undefined) {
    return answer;
  }
  if (redirects === MAX_REDIRECTS) {
    throw new Error(`More than ${MAX_REDIRECTS} redirects`);
  }
  return follow(new URL(location, url), redirects + 1);
}

/** Fetches the text at a URL. */
export async function fetchText(url: string): Promise<Result<string>> {
  try {
    const { status, statusText, headers, body } = await follow(new URL(url), 0);
    if (status < 200 || status > 299) {
      return { ok: false, error: `HTTP ${status}: ${statusText}` };
    }
    const text = await decompress(body, headers["content-encoding"]);
    return { ok: true, value: new TextDecoder().decode(text) };
  } catch (error) {
    return { ok: false, error: messageOf(error) };
  }
}
