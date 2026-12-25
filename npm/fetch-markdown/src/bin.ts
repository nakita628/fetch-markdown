#!/usr/bin/env node
import { run } from "./cli.ts";

process.stdout.on("error", (error: NodeJS.ErrnoException) => {
  // `fetch-markdown ... | head` closes the pipe once it has what it wants.
  if (error.code !== "EPIPE") {
    throw error;
  }
});

const result = await run(process.argv.slice(2));
if (result.ok) {
  process.stdout.write(result.value.endsWith("\n") ? result.value : `${result.value}\n`);
} else {
  process.stderr.write(`${result.error}\n`);
  process.exitCode = 1;
}
