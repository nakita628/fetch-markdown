// Prints what fetch-markdown writes, for documents.test.ts to hold it to from then on. That test
// says how.

import { record } from "./documents.ts";

const [, , count = "100"] = process.argv;
const json = JSON.stringify(record(Number(count)), undefined, 2);

// White space that looks like a space or like nothing is spelled out, so that a diff shows it.
const legible = json.replaceAll(
  /[\u0085\u00A0\u3000\uFEFF]/gu,
  (space) => `\\u${(space.codePointAt(0) ?? 0).toString(16).padStart(4, "0")}`,
);
process.stdout.write(`${legible}\n`);
