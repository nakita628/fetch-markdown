import { spawn } from "node:child_process";
import { once } from "node:events";
import { createServer, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { copyFile, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { text } from "node:stream/consumers";
import { brotliCompressSync, gzipSync } from "node:zlib";

import { afterAll, beforeAll, describe, expect, test } from "vite-plus/test";

const PAGE = "\uFEFF<!DOCTYPE html><title>T</title><h1>Hello</h1><p>a <b>b</b> 日本";
const MARKDOWN = "T\n\n# Hello\n\na **b** 日本\n";
const LLMS = "# llms\n\n> as <b>it</b> is\n";

const ANSWERS: Readonly<Record<string, (response: ServerResponse) => unknown>> = {
  "/page": (response) => response.end(PAGE),
  "/gzip": (response) => {
    response.writeHead(200, { "content-encoding": "gzip" }).end(gzipSync(PAGE));
  },
  "/br": (response) => {
    response.writeHead(200, { "content-encoding": "br" }).end(brotliCompressSync(PAGE));
  },
  "/unknown-encoding": (response) => {
    response.writeHead(200, { "content-encoding": "rot13" }).end(PAGE);
  },
  "/moved": (response) => response.writeHead(301, { location: "moved/again" }).end("moved"),
  "/moved/again": (response) => response.writeHead(307, { location: "../page" }).end("moved"),
  "/loop": (response) => response.writeHead(302, { location: "/loop" }).end(),
  "/cut": (response) => {
    response.writeHead(200, { "content-length": 100 });
    response.write("<p>", () => {
      response.destroy();
    });
  },
  "/llms.txt": (response) => response.end(LLMS),
  "/llms-full.txt": (response) => response.end("full, with no new line at the end"),
};

/** Runs the command in a directory. */
async function fetchMarkdown(cwd: string, ...args: readonly string[]) {
  const bin = resolve(import.meta.dirname, "../dist/bin.js");
  const { INIT_CWD: _, ...env } = process.env;
  const child = spawn(process.execPath, [bin, ...args], { cwd, env });
  const output = Promise.all([text(child.stdout), text(child.stderr)]);
  await once(child, "close");
  const [stdout, stderr] = await output;
  return { status: child.exitCode, stdout, stderr };
}

describe("fetch-markdown", () => {
  const server = createServer((request, response) => {
    const answer = ANSWERS[request.url ?? ""];
    if (answer === undefined) {
      response.writeHead(404).end();
    } else {
      answer(response);
    }
  });
  let url = "";
  let directory = "";

  beforeAll(async () => {
    await once(server.listen(0, "127.0.0.1"), "listening");
    url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
    directory = await mkdtemp(join(tmpdir(), "fetch-markdown-"));
    const config = {
      search: { page: `${url}/page` },
      llms: { one: `${url}/llms.txt`, two: `${url}/llms.txt` },
      "llm-full": { one: `${url}/llms-full.txt` },
    };
    await writeFile(
      join(directory, "fetch-markdown.config.ts"),
      `const config: object = ${JSON.stringify(config)}; export default config;`,
    );
  });

  afterAll(async () => {
    server.close();
    await rm(directory, { recursive: true });
  });

  test.each([[], ["-h"], ["--help"], ["search", "--help"], ["nothing", "-h"]])(
    "helps with %j",
    async (...args) => {
      const { status, stdout } = await fetchMarkdown(directory, ...args);
      expect(status).toBe(0);
      expect(stdout).toMatch(/^Usage: fetch-markdown \[command\] \[options\]\n/u);
    },
  );

  test.each(["/page", "/gzip", "/br", "/moved"])("search converts the page at %s", async (path) => {
    const result = await fetchMarkdown(directory, "search", `${url}${path}`);
    expect(result).toStrictEqual({ status: 0, stdout: MARKDOWN, stderr: "" });
  });

  test("search takes a key", async () => {
    const result = await fetchMarkdown(directory, "search", "page");
    expect(result).toStrictEqual({ status: 0, stdout: MARKDOWN, stderr: "" });
  });

  // Node.js takes a config for something else than a module, or warns, by what is in the package.json.
  test.each(["{}", '{ "type": "commonjs" }', '{ "type": "module" }'])(
    "search takes a key next to a package.json with %s",
    async (manifest) => {
      const project = await mkdtemp(join(directory, "project-"));
      await copyFile(
        join(directory, "fetch-markdown.config.ts"),
        join(project, "fetch-markdown.config.ts"),
      );
      await writeFile(join(project, "package.json"), manifest);
      const result = await fetchMarkdown(project, "search", "page");
      expect(result).toStrictEqual({ status: 0, stdout: MARKDOWN, stderr: "" });
    },
  );

  test("docs leaves the text as it is", async () => {
    const result = await fetchMarkdown(directory, "docs", `${url}/llms.txt`);
    expect(result).toStrictEqual({ status: 0, stdout: LLMS, stderr: "" });
  });

  test("docs takes a key", async () => {
    const result = await fetchMarkdown(directory, "docs", "one");
    expect(result).toStrictEqual({ status: 0, stdout: LLMS, stderr: "" });
  });

  test("docs takes a key for the full text", async () => {
    const { status, stdout } = await fetchMarkdown(directory, "docs", "one", "--full");
    expect({ status, stdout }).toStrictEqual({
      status: 0,
      stdout: "full, with no new line at the end\n",
    });
  });

  test.each([
    [["search"], "search command requires a URL or key argument."],
    [["docs"], "docs command requires a URL or key argument."],
    [["get"], "Unknown command: get. Run with --help for usage."],
    [["search", "x"], 'Key "x" not found. Available: page'],
    [["docs", "constructor"], 'Key "constructor" not found. Available: one, two'],
    [["docs", "two", "--full"], 'Key "two" not found. Available: one'],
    [["search", "https://"], "Invalid URL"],
    [["search", "http://127.0.0.1:1"], "connect ECONNREFUSED 127.0.0.1:1"],
  ])("%j is an error", async (args, error) => {
    const result = await fetchMarkdown(directory, ...args);
    expect(result).toStrictEqual({ status: 1, stdout: "", stderr: `${error}\n` });
  });

  test.each([
    ["/nowhere", "HTTP 404: Not Found"],
    ["/loop", "More than 20 redirects"],
    ["/cut", "HOST closed the connection too early"],
    ["/unknown-encoding", "Unknown content encoding: rot13"],
  ])("a page that does not arrive is an error: %s", async (path, error) => {
    const result = await fetchMarkdown(directory, "search", `${url}${path}`);
    const stderr = `${error.replace("HOST", new URL(url).host)}\n`;
    expect(result).toStrictEqual({ status: 1, stdout: "", stderr });
  });
});
