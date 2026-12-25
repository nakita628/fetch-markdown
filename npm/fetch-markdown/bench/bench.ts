// How long fetch-markdown takes to convert a page:
//
//     bazel run //npm/fetch-markdown:bench

import { htmlToMarkdown } from "fetch-markdown/core";

import { page } from "./page.ts";

const SECONDS = 1;

/** The median of the milliseconds that a conversion takes. */
function measure(html: string): number {
  const times: number[] = [];
  const end = performance.now() + SECONDS * 1000;
  for (let now = performance.now(); now < end || times.length < 5;) {
    htmlToMarkdown(html);
    const then = now;
    now = performance.now();
    times.push(now - then);
  }
  return times.toSorted((a, b) => a - b)[times.length >> 1] ?? Number.NaN;
}

for (const sections of [2, 20, 200]) {
  const html = page(sections);
  const size = `${Math.round(html.length / 1000)} kB`.padStart(8);
  process.stdout.write(`${size}${`${measure(html).toPrecision(3)} ms`.padStart(12)}\n`);
}
