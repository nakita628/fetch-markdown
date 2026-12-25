import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { defineConfig as defineConfigInRoot } from "fetch-markdown";
import { defineConfig, parseConfig, readConfig } from "fetch-markdown/config";
import { afterEach, beforeEach, describe, expect, test, vi } from "vite-plus/test";

const config = {
  search: { example: "https://example.com" },
  llms: { hono: "https://hono.dev/llms.txt", vite: "http://vite.dev/llms.txt" },
  "llm-full": { hono: "https://hono.dev/llms-full.txt" },
};

describe("defineConfig", () => {
  test("hands back what it is given", () => {
    expect(defineConfig(config)).toBe(config);
  });

  test("is what the package itself exports", () => {
    expect(defineConfigInRoot).toBe(defineConfig);
  });
});

describe("parseConfig", () => {
  test("takes a valid config", () => {
    expect(parseConfig(config)).toStrictEqual({ ok: true, value: config });
  });

  test("fills in what is left out", () => {
    expect(parseConfig({ search: undefined, llms: config.llms })).toStrictEqual({
      ok: true,
      value: { search: {}, llms: config.llms, "llm-full": {} },
    });
  });

  test.each(["text", 1, null, undefined, [], [config]])("rejects %j", (value) => {
    const error = "Invalid config: must be an object";
    expect(parseConfig(value)).toStrictEqual({ ok: false, error });
  });

  describe.each(["search", "llms", "llm-full"])("%s", (field) => {
    test.each(["text", "", 1, null, ["https://example.com"], { example: 123 }])(
      "rejects %j",
      (value) => {
        const error = `Invalid config: ${field} must be an object of strings`;
        expect(parseConfig({ [field]: value })).toStrictEqual({ ok: false, error });
      },
    );

    test.each(["not a url", "", "ftp://example.com", "//example.com"])(
      "rejects the URL %j",
      (url) => {
        const error = `Invalid config: ${field}.example must be a URL starting with http:// or https://`;
        expect(parseConfig({ [field]: { example: url } })).toStrictEqual({ ok: false, error });
      },
    );
  });
});

describe("readConfig", () => {
  let directory = "";

  beforeEach(async () => {
    directory = await mkdtemp(join(tmpdir(), "fetch-markdown-"));
    vi.stubEnv("INIT_CWD", directory);
  });

  afterEach(async () => {
    vi.unstubAllEnvs();
    await rm(directory, { recursive: true });
  });

  test("reads the directory the command was called in", async () => {
    vi.stubEnv("INIT_CWD", resolve(import.meta.dirname, "fixtures/project"));
    expect(await readConfig()).toStrictEqual({
      ok: true,
      value: {
        search: { hono: "https://hono.dev/" },
        llms: { hono: "https://hono.dev/llms.txt", vite: "https://vite.dev/llms.txt" },
        "llm-full": { hono: "https://hono.dev/llms-full.txt" },
      },
    });
  });

  test("says where it looked for a config", async () => {
    const error = `Config not found: ${join(directory, "fetch-markdown.config.ts")}`;
    expect(await readConfig()).toStrictEqual({ ok: false, error });
  });

  test("says when there is no default export", async () => {
    await writeFile(join(directory, "fetch-markdown.config.ts"), "export const config = {};");
    const error = "Config must export default object";
    expect(await readConfig()).toStrictEqual({ ok: false, error });
  });

  test("says what the config throws", async () => {
    await writeFile(join(directory, "fetch-markdown.config.ts"), 'throw new Error("no luck");');
    expect(await readConfig()).toStrictEqual({ ok: false, error: "no luck" });
  });
});
