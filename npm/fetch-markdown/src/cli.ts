import type { Config } from "./config.ts";
import { fetchText } from "./fetch.ts";
import type { Result } from "./result.ts";

const HELP = `Usage: fetch-markdown [command] [options]

Commands:
  docs <url|key>     Fetch llms.txt (URL or config key)
  search <url|key>   Fetch URL and convert to Markdown (URL or config key)

Options:
  --full             Use llm-full URL (with docs key)
  -h, --help         Display help`;

/** The URL a target of a command stands for: itself, or the one the config has under that key. */
async function resolveUrl(target: string, field: keyof Config): Promise<Result<string>> {
  if (target.startsWith("http://") || target.startsWith("https://")) {
    return { ok: true, value: target };
  }
  const [{ enableCompileCache }, { readConfig }] = await Promise.all([
    import("node:module"),
    import("./config.ts"),
  ]);
  // Taking the types off the config costs more than all the rest of the command. Node.js does it
  // once and keeps the result.
  enableCompileCache();
  const config = await readConfig();
  if (!config.ok) {
    return config;
  }
  const urls = new Map(Object.entries(config.value[field]));
  const url = urls.get(target);
  if (url === undefined) {
    const available =
      urls.size > 0
        ? `Available: ${[...urls.keys()].join(", ")}`
        : `No keys configured in ${field}.`;
    return { ok: false, error: `Key "${target}" not found. ${available}` };
  }
  return { ok: true, value: url };
}

/** Runs the command with some arguments, up to what it prints. */
export async function run(args: readonly string[]): Promise<Result<string>> {
  const [command, target] = args;
  if (command === undefined || args.includes("-h") || args.includes("--help")) {
    return { ok: true, value: HELP };
  }
  if (command !== "docs" && command !== "search") {
    return { ok: false, error: `Unknown command: ${command}. Run with --help for usage.` };
  }
  if (target === undefined || target === "") {
    return { ok: false, error: `${command} command requires a URL or key argument.` };
  }

  if (command === "docs") {
    const url = await resolveUrl(target, args.includes("--full") ? "llm-full" : "llms");
    return url.ok ? fetchText(url.value) : url;
  }
  const url = await resolveUrl(target, "search");
  if (!url.ok) {
    return url;
  }
  // The addon loads while the page is on its way.
  const [html, { htmlToMarkdown }] = await Promise.all([fetchText(url.value), import("./core.ts")]);
  return html.ok ? { ok: true, value: htmlToMarkdown(html.value) } : html;
}
