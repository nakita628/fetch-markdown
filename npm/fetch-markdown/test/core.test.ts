import { basename } from "node:path";

import { htmlToMarkdown, type Options } from "fetch-markdown/core";
import { describe, expect, test } from "vite-plus/test";

type Report = {
  readonly header: { readonly glibcVersionRuntime?: string };
  readonly sharedObjects: readonly string[];
};

/** The file name of the addon for this platform. Only glibc has a version in the report. */
function addonFor({ header }: Report): string {
  const platform = `${process.platform}-${process.arch}`;
  if (process.platform !== "linux") {
    return `fetch-markdown.${platform}.node`;
  }
  return `fetch-markdown.${platform}-${header.glibcVersionRuntime === undefined ? "musl" : "gnu"}.node`;
}

const html = `<h1>T</h1><p>a <em>b</em> <b>c</b> <code> d </code><br>e</p><ul><li>f</ul><hr>
  <pre><code class="language-js">g</code></pre><a href="/h">i</a>`;

describe("the addon", () => {
  test("is the one for this platform", () => {
    const report = process.report.getReport() as Report;
    const loaded = report.sharedObjects.map((path) => basename(path));
    expect(loaded.filter((file) => file.startsWith("fetch-markdown."))).toStrictEqual([
      addonFor(report),
    ]);
  });
});

describe("htmlToMarkdown", () => {
  test("converts HTML to Markdown", () => {
    expect(htmlToMarkdown(html)).toBe(
      "# T\n\na _b_ **c** `d`  \ne\n\n*   f\n\n* * *\n\n```js\ng\n```\n\n[i](/h)",
    );
  });

  test.each<[Options, string, string]>([
    [{ headingStyle: "setext" }, "# T", "T\n="],
    [{ hr: "---" }, "* * *", "---"],
    [{ bulletListMarker: "-" }, "*   f", "-   f"],
    [{ bulletListMarker: "+" }, "*   f", "+   f"],
    [{ codeBlockStyle: "indented" }, "```js\ng\n```", "    g"],
    [{ fence: "~~~" }, "```js\ng\n```", "~~~js\ng\n~~~"],
    [{ emDelimiter: "*" }, "_b_", "*b*"],
    [{ strongDelimiter: "__" }, "**c**", "__c__"],
    [{ linkStyle: "referenced" }, "[i](/h)", "[i][1]\n\n[1]: /h"],
    [{ linkStyle: "referenced", linkReferenceStyle: "collapsed" }, "[i](/h)", "[i][]\n\n[i]: /h"],
    [{ linkStyle: "referenced", linkReferenceStyle: "shortcut" }, "[i](/h)", "[i]\n\n[i]: /h"],
    [{ br: "\\" }, "`  \ne", "`\\\ne"],
    [{ preformattedCode: true }, "`d`", "`  d  `"],
  ])("takes %j", (options, before, after) => {
    expect(htmlToMarkdown(html, options)).toBe(htmlToMarkdown(html).replace(before, after));
  });

  test("takes an option that is undefined for one that is not given", () => {
    expect(htmlToMarkdown(html, { hr: undefined, fence: undefined })).toBe(htmlToMarkdown(html));
  });

  test("keeps every character of every script", () => {
    for (const text of ["ascii", "latin é", "日本語", "emoji 😀", "mixed é 日本 😀"]) {
      expect(htmlToMarkdown(`<p>${text}</p>`)).toBe(text);
    }
  });

  test.each([
    [{ headingStyle: "underlined" }, 'headingStyle: expected "atx" or "setext", got "underlined"'],
    [{ fence: "``" }, 'fence: expected "```" or "~~~", got "``"'],
    [{ hr: 1 }, "hr: "],
    [{ preformattedCode: "yes" }, "preformattedCode: "],
  ])("throws at %j", (options, message) => {
    expect(() => htmlToMarkdown(html, options as Options)).toThrow(message);
  });

  test("throws at what is not a string", () => {
    expect(() => htmlToMarkdown(1 as unknown as string)).toThrow("html: expected a string");
  });
});
