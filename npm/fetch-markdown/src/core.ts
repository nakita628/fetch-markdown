import { createRequire } from "node:module";

/** How the Markdown is written where Markdown leaves a choice. */
export type Options = {
  /** `# Heading`, or a line under the first two levels. Default: `atx`. */
  readonly headingStyle?: "atx" | "setext" | undefined;
  /** What a thematic break is written as. Default: `* * *`. */
  readonly hr?: string | undefined;
  /** What an item of an unordered list starts with. Default: `*`. */
  readonly bulletListMarker?: "*" | "-" | "+" | undefined;
  /** Whether code stands between fences or is indented by four spaces. Default: `fenced`. */
  readonly codeBlockStyle?: "fenced" | "indented" | undefined;
  /** What a fence is made of. Default: three backticks. */
  readonly fence?: "```" | "~~~" | undefined;
  /** What stands on both sides of emphasised text. Default: `_`. */
  readonly emDelimiter?: "_" | "*" | undefined;
  /** What stands on both sides of strongly emphasised text. Default: `**`. */
  readonly strongDelimiter?: "**" | "__" | undefined;
  /** Whether a link has its address right after it or at the end of the document. Default: `inlined`. */
  readonly linkStyle?: "inlined" | "referenced" | undefined;
  /** How a link points to an address at the end: `[text][1]`, `[text][]` or `[text]`. Default: `full`. */
  readonly linkReferenceStyle?: "full" | "collapsed" | "shortcut" | undefined;
  /** What a line break is written as, before the new line itself. Default: two spaces. */
  readonly br?: string | undefined;
  /** Whether inline code keeps its white space as it is. Default: `false`. */
  readonly preformattedCode?: boolean | undefined;
};

type Addon = {
  readonly htmlToMarkdown: (html: string, options?: Options) => string;
};

// The package holds an addon for each platform it runs on. Linux has two, for the two C libraries
// a distribution comes with. musl's goes first: glibc turns it down, while musl would take glibc's.
function loadAddon(): Addon {
  const require: (path: string) => Addon = createRequire(import.meta.url);
  const platform = `${process.platform}-${process.arch}`;
  const names = process.platform === "linux" ? [`${platform}-musl`, `${platform}-gnu`] : [platform];
  const errors: unknown[] = [];
  for (const name of names) {
    try {
      return require(`../fetch-markdown.${name}.node`);
    } catch (error) {
      errors.push(error);
    }
  }
  throw new AggregateError(errors, `fetch-markdown has no addon that loads on ${platform}`);
}

const addon = loadAddon();

/**
 * Converts HTML to Markdown.
 *
 * @throws when an option has a value it does not take
 */
export function htmlToMarkdown(html: string, options?: Options): string {
  return addon.htmlToMarkdown(html, options);
}
