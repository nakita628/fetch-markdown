// Fails on every change to the Markdown that fetch-markdown writes, so that none goes unnoticed. If
// the change is meant, record it, and the diff of documents.json shows what it does:
//
//     bazel run //npm/fetch-markdown:record > npm/fetch-markdown/test/fixtures/documents.json
//
// When only the digest is another, the change is too rare to show in a hundred documents. To see it,
// have all of them printed before the change and after it, and compare the two files:
//
//     bazel run //npm/fetch-markdown:record -- 100000 > after.json

import { readFileSync } from "node:fs";

import { htmlToMarkdown } from "fetch-markdown/core";
import { describe, expect, test } from "vite-plus/test";

import { digest, type Recorded } from "./documents.ts";

const recorded = JSON.parse(
  readFileSync(new URL("fixtures/documents.json", import.meta.url), "utf8"),
) as Recorded;

describe("htmlToMarkdown", () => {
  test("writes the Markdown that is recorded for each document", () => {
    const changed = recorded.documents
      .map((each) => ({ ...each, now: htmlToMarkdown(each.html, each.options) }))
      .filter((each) => each.now !== each.markdown);
    expect(recorded.documents).toHaveLength(100);
    expect(changed.slice(0, 5)).toStrictEqual([]);
  });

  // The Intel Macs of GitHub take longer than the five seconds that a test has by default.
  test("writes the same as ever for 100,000 documents", { timeout: 60_000 }, () => {
    expect(digest()).toBe(recorded.sha256);
  });
});
