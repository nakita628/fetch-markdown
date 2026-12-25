import { existsSync } from "node:fs";
import { registerHooks } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { messageOf, type Result } from "./result.ts";

/** URLs by the keys that stand for them on the command line. */
export type Sources = Readonly<Record<string, string>>;

/** What `fetch-markdown.config.ts` exports. */
export type Config = {
  /** Pages, for `fetch-markdown search <key>`. */
  readonly search?: Sources;
  /** Files called `llms.txt`, for `fetch-markdown docs <key>`. */
  readonly llms?: Sources;
  /** Files called `llms-full.txt`, for `fetch-markdown docs <key> --full`. */
  readonly "llm-full"?: Sources;
};

/** Gives the config its type. */
export function defineConfig(config: Config): Config {
  return config;
}

function parseSources(config: object, field: keyof Config): Result<Sources> {
  const sources = new Map<string, unknown>(Object.entries(config)).get(field);
  if (sources === undefined) {
    return { ok: true, value: {} };
  }
  const isObject = typeof sources === "object" && sources !== null && !Array.isArray(sources);
  const entries: [string, unknown][] = isObject ? Object.entries(sources) : [];
  if (!isObject || !entries.every((entry) => typeof entry[1] === "string")) {
    return { ok: false, error: `Invalid config: ${field} must be an object of strings` };
  }
  const urls = entries.map(([key, url]) => [key, String(url)] as const);
  const invalid = urls.find(([, url]) => !/^https?:\/\//u.test(url));
  if (invalid !== undefined) {
    return {
      ok: false,
      error: `Invalid config: ${field}.${invalid[0]} must be a URL starting with http:// or https://`,
    };
  }
  return { ok: true, value: Object.fromEntries(urls) };
}

/** Checks a config, and fills in what it leaves out. */
export function parseConfig(config: unknown): Result<Required<Config>> {
  if (typeof config !== "object" || config === null || Array.isArray(config)) {
    return { ok: false, error: "Invalid config: must be an object" };
  }
  const search = parseSources(config, "search");
  if (!search.ok) {
    return search;
  }
  const llms = parseSources(config, "llms");
  if (!llms.ok) {
    return llms;
  }
  const llmFull = parseSources(config, "llm-full");
  if (!llmFull.ok) {
    return llmFull;
  }
  return {
    ok: true,
    value: { search: search.value, llms: llms.value, "llm-full": llmFull.value },
  };
}

/** Loads a file as a module in TypeScript, whichever kind the package it is in has by default. */
async function importTypeScript(url: string): Promise<unknown> {
  const hooks = registerHooks({
    load: (loading, context, next) =>
      next(loading, loading === url ? { ...context, format: "module-typescript" } : context),
  });
  try {
    return await import(url);
  } finally {
    hooks.deregister();
  }
}

/** Reads `fetch-markdown.config.ts` from the directory the command was run in. */
export async function readConfig(): Promise<Result<Required<Config>>> {
  // A package manager runs a script in the directory of its package, and says where it was called.
  const path = resolve(process.env["INIT_CWD"] ?? process.cwd(), "fetch-markdown.config.ts");
  if (!existsSync(path)) {
    return { ok: false, error: `Config not found: ${path}` };
  }
  try {
    const module = await importTypeScript(pathToFileURL(path).href);
    const config =
      typeof module === "object" && module !== null && "default" in module
        ? module.default
        : undefined;
    if (config === undefined) {
      return { ok: false, error: "Config must export default object" };
    }
    return parseConfig(config);
  } catch (error) {
    return { ok: false, error: messageOf(error) };
  }
}
