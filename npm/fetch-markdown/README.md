# fetch-markdown

Get a web page as Markdown, or an [llms.txt](https://llmstxt.org/) as it is. The converter is
written in Rust.

## Install

```bash
npm install -D fetch-markdown
```

It needs Node.js 22.18 or later, on Linux (glibc 2.28 or later, or musl), macOS or Windows, on x64
or arm64.

## Usage

```bash
# A page as Markdown
npx fetch-markdown search https://example.com

# The same, by a key of the config
npx fetch-markdown search example

# An llms.txt
npx fetch-markdown docs https://hono.dev/llms.txt

# The same, by a key of the config
npx fetch-markdown docs hono

# An llms-full.txt, by a key of the config
npx fetch-markdown docs hono --full
```

What it gets goes to the standard output, what goes wrong to the standard error. It gives up on a
server that is silent for 30 seconds.

## Config (optional)

Keys to use in place of URLs, in the directory the command is run in.

```ts
// fetch-markdown.config.ts
import { defineConfig } from "fetch-markdown";

export default defineConfig({
  search: {
    example: "https://example.com",
  },
  llms: {
    hono: "https://hono.dev/llms.txt",
  },
  "llm-full": {
    hono: "https://hono.dev/llms-full.txt",
  },
});
```

## In a program

```ts
import { htmlToMarkdown } from "fetch-markdown/core";

htmlToMarkdown("<h1>Title</h1><p>Some <b>bold</b> text");
// # Title
//
// Some **bold** text

htmlToMarkdown("<ul><li>One</li></ul>", { bulletListMarker: "-" });
// -   One
```

Every option may be left out:

| Option               | What it sets                                                        | Values                                | Default     |
| -------------------- | ------------------------------------------------------------------- | ------------------------------------- | ----------- |
| `headingStyle`       | `#` before a heading, or a line under the first two levels          | `"atx"`, `"setext"`                   | `"atx"`     |
| `hr`                 | A thematic break                                                    | any string                            | `"* * *"`   |
| `bulletListMarker`   | What an item of an unordered list starts with                       | `"*"`, `"-"`, `"+"`                   | `"*"`       |
| `codeBlockStyle`     | Code between fences, or indented by four spaces                     | `"fenced"`, `"indented"`              | `"fenced"`  |
| `fence`              | What a fence is made of                                             | `"```"`, `"~~~"`                      | `"```"`     |
| `emDelimiter`        | Both sides of emphasised text                                       | `"_"`, `"*"`                          | `"_"`       |
| `strongDelimiter`    | Both sides of strongly emphasised text                              | `"**"`, `"__"`                        | `"**"`      |
| `linkStyle`          | The address of a link right after it, or at the end of the document | `"inlined"`, `"referenced"`           | `"inlined"` |
| `linkReferenceStyle` | How a link points to the end: `[text][1]`, `[text][]` or `[text]`   | `"full"`, `"collapsed"`, `"shortcut"` | `"full"`    |
| `br`                 | A line break, before the new line itself                            | any string                            | two spaces  |
| `preformattedCode`   | Whether inline code keeps its white space                           | `true`, `false`                       | `false`     |

Any other value throws an error.

A page of 52 kB takes 0.13 ms to convert, and one of 518 kB 1.4 ms, with Node.js 24 in a Linux
container on an Apple silicon Mac.

## License

Distributed under the MIT License. See [LICENSE](https://github.com/nakita628/fetch-markdown?tab=MIT-1-ov-file) for more information.
