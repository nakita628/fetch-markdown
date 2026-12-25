// A page of documentation, as HTML: what fetch-markdown is mostly used on, and the same on every
// run.

const PROSE = [
  "The router matches a request against the routes in the order they were added.",
  "Handlers that come <em>later</em> run only when the ones before them call <code>next()</code>.",
  'See the <a href="/docs/guides/routing" title="Routing">guide to routing</a> for the details.',
  "Values under 1_000 are kept as they are; anything above is rounded &amp; logged.",
  "<strong>Note:</strong> this changed in 4.0, where <code>app.use(*)</code> no longer matches /*.",
];

const CODE = `<pre class="shiki"><code class="language-ts">import { Hono } from &quot;hono&quot;

const app = new Hono()
app.get(&quot;/posts/:id&quot;, (c) =&gt; {
  return c.json({ id: c.req.param(&quot;id&quot;) })
})
</code></pre>`;

function paragraph(index: number): string {
  const sentences = PROSE.map((_, offset) => PROSE[(index + offset) % PROSE.length]);
  return `<p class="mt-4 leading-7">${sentences.slice(0, 2 + (index % 3)).join("\n    ")}</p>`;
}

function section(index: number): string {
  const items = [1, 2, 3, 4].map(
    (item) =>
      `<li class="ml-6"><a href="#s${index}-${item}">Case ${item}</a>: ${paragraph(item)}</li>`,
  );
  return `
  <section id="s${index}" class="border-b px-4">
    <h2><a class="anchor" href="#s${index}" aria-hidden="true">#</a> ${index}. Routing</h2>
    ${paragraph(index)}
    ${CODE}
    <ul class="list-disc">
      ${items.join("\n      ")}
    </ul>
    <blockquote>${paragraph(index + 1)}</blockquote>
    <table><tbody><tr><td>${index}</td><td><img src="/img/${index}.png" alt="Diagram"></td></tr></tbody></table>
  </section>`;
}

/** A page with so many sections, each of which is some 3 kB of HTML. */
export function page(sections: number): string {
  const body = Array.from({ length: sections }, (_, index) => section(index + 1));
  return `<!DOCTYPE html>
<html lang="en">
<head><title>Routing</title><style>.mt-4 { margin: 1rem }</style></head>
<body>
<nav><ul><li><a href="/">Home</a></li><li><a href="/docs">Docs</a></li></ul></nav>
<main><h1>Routing</h1>${body.join("")}</main>
<script>console.log("ready")</script>
</body>
</html>`;
}
