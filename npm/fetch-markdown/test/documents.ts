// Random HTML, and random options to convert it with. A seed always gives the same ones.
//
// The HTML is odd rather than broken. shared/rust-fetch-markdown/tests/convert.rs has what is left
// out here: a `<` that opens nothing, an end tag that does not end, a list that starts at something
// other than a number, and a reference to no character.

import { createHash } from "node:crypto";

import { htmlToMarkdown, type Options } from "fetch-markdown/core";

/** What fetch-markdown wrote when it was last recorded. */
export type Recorded = {
  /** A digest of the Markdown for 100,000 documents. */
  readonly sha256: string;
  /** The first of them, with their Markdown. */
  readonly documents: readonly {
    readonly options: Options;
    readonly html: string;
    readonly markdown: string;
  }[];
};

type AllOptions = { readonly [Name in keyof Options]-?: Exclude<Options[Name], undefined> };

const TEXT = [
  ["a", "b", "word", "foo bar", "x\n    y", "   x   ", "日本", "é", "😀", "$", ",", ":", ";"],
  [" ", "  ", "\n", "\t", "\r\n", " \n ", "\n\n", "\u00A0", "\u3000", "\uFEFF", "\u000B", "\u0085"],
  ["*", "_", "`", "``", "```", "~", "~~~", "\\", "[", "]", "(", ")", "!", "|", "'", '"', ">", "&"],
  ["1. ", "12. x", "- ", "-", "+ ", "+", "=", "===", "# ", "#", "###### x", "####### x", "> ", "."],
  [
    "&amp;",
    "&lt;",
    "&gt;",
    "&nbsp;",
    "&#32;",
    "&#10;",
    "&#42;",
    "&#x5f;",
    "&copy;",
    "&none;",
    "&;",
  ],
].flat();
const VALUES = [
  ["", " ", "\n", "u", "/x y", "http://a.b/(c)", "a&amp;b", 'q"q', "q'q", " x", "a)b(c", "x>y"],
  ["1\n  2", "1\n\n\n2", "language-js", "hljs language-ts x", "language-", "日本", "a\\b"],
].flat();
const CONTAINERS = [
  ["p", "div", "span", "a", "b", "strong", "i", "em", "code", "pre", "blockquote", "ul", "ol"],
  ["li", "h1", "h2", "h3", "h6", "table", "tr", "td", "th", "tbody", "section", "nav", "html"],
  ["body", "head", "title", "noscript", "video", "audio", "iframe", "s", "x-y", "P", "DIV", "Em"],
].flat();
const VOIDS = ["br", "hr", "img", "input", "wbr", "BR"];
const RAW = ["", " ", "var x", " x ", "\n x\n", "a>b", "a<b", "</b>"];
const OTHERS = ["<!--c-->", "<!-- <p> > -->", "<!DOCTYPE html>", "<?xml v?>", "<![CDATA[x]]>"];
const ATTRIBUTES: Readonly<Record<string, readonly string[]>> = {
  a: ["href", "title"],
  img: ["src", "alt", "title"],
  code: ["class"],
  ol: ["start"],
};

class Documents {
  #state: number;

  constructor(seed: number) {
    this.#state = seed;
  }

  /** A number from 0 up to 1, by mulberry32. */
  #next(): number {
    this.#state = Math.trunc(this.#state + 0x6d_2b_79_f5) % 2 ** 32;
    let bits = Math.imul(this.#state ^ (this.#state >>> 15), 1 | this.#state);
    bits = (bits + Math.imul(bits ^ (bits >>> 7), 61 | bits)) ^ bits;
    return ((bits ^ (bits >>> 14)) >>> 0) / 2 ** 32;
  }

  #below(end: number): number {
    return Math.floor(this.#next() * end);
  }

  #pick<Item>(items: readonly Item[]): Item {
    return items[this.#below(items.length)] as Item;
  }

  #repeat(times: number, piece: () => string): string {
    return Array.from({ length: times }, piece).join("");
  }

  #attribute(name: string): string {
    const value = name === "start" ? String(this.#below(30) - 5) : this.#pick(VALUES);
    const quote = this.#pick(['"', '"', "'", ""]);
    const bare = quote === "" ? value.replaceAll(/[\s>"'=]/gu, "") || "v" : value;
    const equals = this.#pick(["=", "=", "=", " = "]);
    return ` ${name}${equals}${quote}${quote === "" ? bare : value.replaceAll(quote, "")}${quote}`;
  }

  #attributes(tag: string): string {
    const known = ATTRIBUTES[tag];
    const names = known ?? ["id", "title"];
    const chosen = names.filter(() => this.#next() < (known === undefined ? 0.05 : 0.7));
    return (
      chosen.map((name) => this.#attribute(name)).join("") + this.#pick(["", "", "", " /", "\n"])
    );
  }

  #element(depth: number): string {
    const tag = this.#pick(CONTAINERS);
    const open = `<${tag}${this.#attributes(tag)}>`;
    if (tag === "pre" && this.#next() < 0.7) {
      return `${open}<code${this.#attributes("code")}>${this.#content(depth - 1)}</code></pre>`;
    }
    if (tag === "ul" || tag === "ol") {
      const items = this.#repeat(this.#below(4), () => `<li>${this.#content(depth - 1)}</li>\n`);
      return `${open}${items}</${tag}>`;
    }
    const content = this.#content(depth - 1);
    // Now and then a tag has no counterpart.
    return this.#pick([
      ...Array.from({ length: 20 }, () => `${open}${content}</${tag}>`),
      `${open}${content}`,
      `${content}</${tag} >`,
    ]);
  }

  #node(depth: number): string {
    const kind = this.#next();
    if (kind < 0.45 || depth === 0) {
      return this.#repeat(1 + this.#below(4), () => this.#pick(TEXT));
    }
    if (kind < 0.9) {
      return this.#element(depth);
    }
    if (kind < 0.96) {
      const tag = this.#pick(VOIDS);
      return `<${tag}${this.#attributes(tag)}>`;
    }
    const raw = this.#pick(["script", "style"]);
    return this.#pick([`<${raw}>${this.#pick(RAW)}</${raw}>`, this.#pick(OTHERS)]);
  }

  #content(depth: number): string {
    return this.#repeat(this.#below(4), () => this.#node(depth));
  }

  /** The next document. */
  html(): string {
    return this.#repeat(1 + this.#below(4), () => this.#node(4));
  }

  /** Options for the next document: the defaults for every other one. */
  options(): Partial<AllOptions> {
    if (this.#next() < 0.5) {
      return {};
    }
    return {
      headingStyle: this.#pick(["atx", "setext"]),
      hr: this.#pick(["* * *", "---", ""]),
      bulletListMarker: this.#pick(["*", "-", "+"]),
      codeBlockStyle: this.#pick(["fenced", "indented"]),
      fence: this.#pick(["```", "~~~"]),
      emDelimiter: this.#pick(["_", "*"]),
      strongDelimiter: this.#pick(["**", "__"]),
      linkStyle: this.#pick(["inlined", "referenced"]),
      linkReferenceStyle: this.#pick(["full", "collapsed", "shortcut"]),
      br: this.#pick(["  ", "\\", ""]),
      preformattedCode: this.#pick([false, true]),
    };
  }
}

const SEED = 20_260_101;

/** A digest of the Markdown for 100,000 documents. */
export function digest(): string {
  const documents = new Documents(SEED);
  const hash = createHash("sha256");
  for (let count = 0; count < 100_000; count += 1) {
    hash.update(htmlToMarkdown(documents.html(), documents.options())).update("\0");
  }
  return hash.digest("hex");
}

/** What fetch-markdown writes now, with so many documents in full. */
export function record(count: number): Recorded {
  const random = new Documents(SEED);
  const documents = Array.from({ length: count }, () => {
    const html = random.html();
    const options = random.options();
    return { options, html, markdown: htmlToMarkdown(html, options) };
  });
  return { sha256: digest(), documents };
}
