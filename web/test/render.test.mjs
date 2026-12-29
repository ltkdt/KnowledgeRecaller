// Renderer tests for web/js/render.js: the Markdown subset the knowledge base relies on.
//
// Code blocks matter for every card type (problem, question, answer), so these lock in
// the behaviours that are easy to regress: `$` inside code must not become math, a
// ``` run inside a longer ```` example must not close it, and emphasis must never
// rewrite the inside of an inline span.

import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

// KaTeX stand-in: marks each math span so tests can tell math from literal text.
globalThis.katex = {
  renderToString: (tex, options) =>
    `<KATEX${options?.displayMode ? "-D" : ""}>${tex}</KATEX>`,
};

const { render } = await import("../js/render.js");

test("a fenced block renders as escaped <pre><code> with its language", () => {
  const html = render("Run this:\n\n```c\nint main() { return 0; }\n```\n");
  assert.match(html, /<pre><code class="language-c">int main\(\) \{ return 0; \}<\/code><\/pre>/);
});

test("a fence without a language still renders", () => {
  assert.equal(render("```\nplain\n```\n"), "<pre><code>plain</code></pre>");
});

test("markup inside a fence is escaped, never executed", () => {
  const html = render("```html\n<script>alert(1)</script>\n```\n");
  assert.match(html, /&lt;script&gt;/);
  assert.doesNotMatch(html, /<script>/);
});

test("$ inside a code fence stays literal instead of becoming math", () => {
  // The regression: shell and make snippets are full of $, and math protection used
  // to run before code was recognised.
  for (const source of [
    "```sh\necho $HOME and $USER\n```\n",
    "```sh\nif [ $? -ne 0 ]; then exit 1; fi\n```\n",
    "```make\n$(CC) -o app app.c\n```\n",
    "```tex\n$x^2$\n```\n",
  ]) {
    const html = render(source);
    assert.doesNotMatch(html, /KATEX/, `math leaked into code: ${source}`);
    assert.match(html, /\$/, "the dollar sign must survive");
  }
});

test("$ inside an inline span stays literal", () => {
  const html = render("The variable `$PATH` matters\n");
  assert.match(html, /<code>\$PATH<\/code>/);
  assert.doesNotMatch(html, /KATEX/);
});

test("math outside code still renders", () => {
  const html = render("Outside code: $x^2$ and `$y$`\n");
  assert.match(html, /<KATEX>x\^2<\/KATEX>/, "prose math renders");
  assert.match(html, /<code>\$y\$<\/code>/, "code stays code");
});

test("display math next to a code block still works", () => {
  const html = render("```c\nint a;\n```\n\nFormula $k$ follows\n");
  assert.match(html, /<pre><code class="language-c">int a;<\/code><\/pre>/);
  assert.match(html, /<KATEX>k<\/KATEX>/);
});

test("a longer fence can contain a shorter one", () => {
  const html = render("````md\n```js\nlet x = 1;\n```\n````\n");
  assert.match(html, /<pre><code class="language-md">```js\nlet x = 1;\n```<\/code><\/pre>/);
});

test("tilde fences work and keep their language", () => {
  assert.equal(render("~~~js\nlet a = 1;\n~~~\n"), '<pre><code class="language-js">let a = 1;</code></pre>');
});

test("an indented block is code, not a paragraph", () => {
  const html = render("Text\n\n    indented_code();\n");
  assert.match(html, /<pre><code>indented_code\(\);<\/code><\/pre>/);
});

test("emphasis inside an inline span is left alone", () => {
  const html = render("Use `snake_case_name` and `*ptr` here\n");
  assert.match(html, /<code>snake_case_name<\/code>/);
  assert.match(html, /<code>\*ptr<\/code>/);
  assert.doesNotMatch(html, /<em>/);
});

test("an inline span right after a word is still a span", () => {
  assert.match(render("call`next`now\n"), /call<code>next<\/code>now/);
});

test("a double-backtick span may contain a backtick", () => {
  assert.match(render("a ``code ` with tick`` b\n"), /<code>code ` with tick<\/code>/);
});

test("code spans work inside tables and lists", () => {
  const table = render("| a | b |\n|---|---|\n| `x` | 1 |\n");
  assert.match(table, /<td><code>x<\/code><\/td>/);
  const list = render("- run `make`\n- then `make test`\n");
  assert.match(list, /<code>make test<\/code>/);
});

// ---------------------------------------------------------------------------
// KaTeX internals must be left alone
// ---------------------------------------------------------------------------
//
// KaTeX draws radicals, stretchy braces and big operators as SVG and sizes them with
// their own width/height attributes inside an overflow-hidden wrapper. A blanket
// `.card-face svg { display: block; height: auto }` overrode that sizing and the
// radical silently vanished from the card. theme.css now scopes those rules to
// `> svg:not(.katex svg)`; these tests pin the structure that decision relies on.

const themeCss = fs.readFileSync(new URL("../css/theme.css", import.meta.url), "utf8");

test("a radical is emitted as an SVG nested inside .katex", () => {
  // The stub above returns a marker, not real math, so load the vendored KaTeX to see
  // the structure the CSS has to cope with.
  const realKatex = (() => {
    const lib = { exports: {} };
    const source = fs.readFileSync(
      new URL("../vendor/katex/katex.min.js", import.meta.url),
      "utf8",
    );
    new Function("module", "exports", source)(lib, lib.exports);
    return lib.exports;
  })();

  const previous = globalThis.katex;
  globalThis.katex = realKatex;
  // `render` reads globalThis.katex at call time, so this uses the real engine.
  const html = render("$$\\beta' = \\omega\\sqrt{\\mu\\varepsilon}$$", []);
  globalThis.katex = previous;

  const radical = html.indexOf('width="400em"');
  assert.notEqual(radical, -1, "KaTeX must emit the radical glyph");
  assert.match(
    html.slice(0, radical),
    /class="katex"/,
    "the radical lives inside .katex, so the figure rules must not reach it",
  );
});

test("figure rules are scoped so they cannot hit KaTeX internals", () => {
  // The regression: an unscoped `svg` selector here removed every radical.
  const figureRules = themeCss.match(/^\.(card-face|problem-body)[^{]*svg[^{]*\{/gm) ?? [];
  assert.ok(figureRules.length > 0, "the app still styles author figures");
  for (const rule of figureRules) {
    assert.match(
      rule,
      /:not\(\.katex svg\)/,
      `every SVG rule must exclude KaTeX internals, found: ${rule.trim()}`,
    );
  }
});

test("an author figure outside .katex is still a direct child", () => {
  const html = render("Intro\n\n<!--svg:0-->\n\nEnd\n", ['<svg id="fig"></svg>']);
  assert.match(html, /<\/p>\n<svg id="fig"><\/svg>\n<p>/);
  assert.doesNotMatch(html, /katex/);
});
