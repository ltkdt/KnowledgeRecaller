// render.js — the single Markdown → HTML renderer.
//
// Used by study mode now and review mode later (Phase 5), so both show identical
// output. Handles the three things the knowledge base relies on:
//   * GFM (tables, strikethrough) → HTML
//   * `$inline$` and `$$display$$` math → KaTeX
//   * `<!--svg:N-->` placeholders → the card's inline SVG, at its original position
//
// Math is protected *before* Markdown rendering and restored after, so LaTeX like
// `a_0 \\div b` never gets mangled into emphasis or code spans by the Markdown pass.

const ESCAPES = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };

export function escapeHtml(text) {
  return String(text).replace(/[&<>"]/g, (ch) => ESCAPES[ch]);
}

// ---------------------------------------------------------------------------
// Math protection
// ---------------------------------------------------------------------------

/** Placeholder wrapper that Markdown will leave untouched. */
const CODE_OPEN = "\u0000code-block:";
const CODE_CLOSE = "\u0000.";
const MATH_OPEN = "\u0000math:";
const MATH_CLOSE = "\u0000";
const MATH_RE = /\u0000math:(\d+)\u0000/g;

/**
 * Replaces `$$…$$` and `$…$` spans with inert placeholders.
 * `$` followed by whitespace, or an unclosed `$`, stays literal (Obsidian rule).
 *
 * Code is skipped entirely: shell snippets are full of `$HOME`, `$?` and `$(make)`,
 * and turning those into math would corrupt the example. Protected code is swapped for
 * a sentinel first and put back byte-for-byte at the end.
 */
export function extractMath(markdown) {
  // Code first: pull fenced blocks and inline spans out of the scan below.
  const code = [];
  const protect = (text) => {
    code.push(text);
    return `${CODE_OPEN}${code.length - 1}${CODE_CLOSE}`;
  };
  const scanned = String(markdown ?? "")
    .replace(/^([ \t]*)(`{3,}|~{3,})[^\n]*\n[\s\S]*?^[ \t]*\2[ \t]*$/gm, protect)
    .replace(/`+[^`\n]*`+/g, protect);

  const spans = [];
  markdown = scanned;
  const store = (tex, displayMode) => {
    spans.push({ tex, displayMode });
    return `${MATH_OPEN}${spans.length - 1}${MATH_CLOSE}`;
  };

  let out = "";
  let i = 0;
  while (i < markdown.length) {
    const ch = markdown[i];
    if (ch !== "$") {
      out += ch;
      i += 1;
      continue;
    }

    if (markdown.startsWith("$$", i)) {
      const end = markdown.indexOf("$$", i + 2);
      if (end !== -1) {
        out += store(markdown.slice(i + 2, end), true);
        i = end + 2;
        continue;
      }
      out += ch;
      i += 1;
      continue;
    }

    const next = markdown[i + 1];
    const closesNext = markdown.indexOf("$", i + 1);
    if (next === undefined || /\s/.test(next) || closesNext === -1) {
      out += ch;
      i += 1;
      continue;
    }

    const tex = markdown.slice(i + 1, closesNext);
    // An empty or space-padded span is not math.
    if (tex.trim() === "" || /\s$/.test(tex)) {
      out += ch;
      i += 1;
      continue;
    }
    out += store(tex, false);
    i = closesNext + 1;
  }

  // Restore the protected code verbatim, marked so the Markdown pass leaves it alone.
  const restored = out.replace(
    new RegExp(`${CODE_OPEN.replace("\u0000", "\\u0000")}(\\d+)${CODE_CLOSE.replace("\u0000", "\\u0000")}`, "g"),
    (whole, idx) => code[Number(idx)] ?? "",
  );
  return { markdown: restored, spans };
}

/** Renders stored math spans back, as KaTeX HTML when available. */
function restoreMath(html, spans) {
  const katex = globalThis.katex;
  return html.replace(MATH_RE, (whole, idx) => {
    const span = spans[Number(idx)];
    if (!span) return whole;
    if (!katex) {
      const delimiter = span.displayMode ? "$$" : "$";
      return `<code class="math-plain">${escapeHtml(`${delimiter}${span.tex}${delimiter}`)}</code>`;
    }
    try {
      return katex.renderToString(span.tex, {
        displayMode: span.displayMode,
        throwOnError: false,
        strict: false,
        output: "html",
      });
    } catch (err) {
      return `<code class="math-error" title="${escapeHtml(String(err))}">${escapeHtml(span.tex)}</code>`;
    }
  });
}

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

/** Minimal GFM subset: headings, paragraphs, lists, tables, code, emphasis. */
function markdownToHtml(markdown) {
  const lines = markdown.replace(/\r\n?/g, "\n").split("\n");
  const out = [];
  let i = 0;

  // Inline code spans are pulled out first and restored last, so emphasis never
  // rewrites the inside of a span (`abc` must stay literal) and a span straight after
  // a word is still recognised.
  const inline = (text) => {
    const spans = [];
    let html = escapeHtml(text).replace(/(`+)([\s\S]*?)\1/g, (whole, runs, body) => {
      spans.push(body);
      return `\u0000code:${spans.length - 1}\u0000`;
    });
    html = html
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
      .replace(/(^|[\s(])\*([^*\n]+)\*/g, "$1<em>$2</em>")
      .replace(/~~([^~]+)~~/g, "<del>$1</del>");
    return html.replace(
      /\u0000code:(\d+)\u0000/g,
      (whole, idx) => `<code>${spans[Number(idx)]}</code>`,
    );
  };

  while (i < lines.length) {
    const line = lines[i];

    if (line.trim() === "") {
      i += 1;
      continue;
    }

    // Fenced code block. The closing run must be at least as long as the opening one,
    // which is what lets a ```md example contain ``` inside it.
    const fence = line.match(/^\s*(`{3,}|~{3,})\s*(\S*)/);
    if (fence) {
      const marker = fence[1];
      const run = marker[0];
      const minLength = marker.length;
      const language = fence[2];
      const body = [];
      i += 1;
      while (i < lines.length) {
        const close = lines[i].match(/^\s*(`{3,}|~{3,})\s*$/);
        if (close && close[1][0] === run && close[1].length >= minLength) break;
        body.push(lines[i]);
        i += 1;
      }
      i += 1;
      const cls = language ? ` class="language-${escapeHtml(language)}"` : "";
      out.push(`<pre><code${cls}>${escapeHtml(body.join("\n"))}</code></pre>`);
      continue;
    }

    // Indented code block: four spaces (or a tab) starting a line.
    if (/^(?: {4}|\t)/.test(line)) {
      const body = [];
      while (i < lines.length && (/^(?: {4}|\t)/.test(lines[i]) || lines[i].trim() === "")) {
        body.push(lines[i].replace(/^(?: {4}|\t)/, ""));
        i += 1;
      }
      // Trailing blank lines belong to the block separator, not the code.
      while (body.length && body[body.length - 1].trim() === "") body.pop();
      out.push(`<pre><code>${escapeHtml(body.join("\n"))}</code></pre>`);
      continue;
    }

    // Heading.
    const heading = line.match(/^(#{1,6})\s+(.*)$/);
    if (heading) {
      const level = heading[1].length;
      out.push(`<h${level}>${inline(heading[2])}</h${level}>`);
      i += 1;
      continue;
    }

    // Pipe table: header row, separator row, then body rows.
    if (/^\s*\|.*\|\s*$/.test(line) && /^\s*\|[\s:|-]+\|\s*$/.test(lines[i + 1] ?? "")) {
      const header = splitRow(line);
      i += 2;
      const rows = [];
      while (i < lines.length && /^\s*\|.*\|\s*$/.test(lines[i])) {
        rows.push(splitRow(lines[i]));
        i += 1;
      }
      const head = header.map((cell) => `<th>${inline(cell)}</th>`).join("");
      const body = rows
        .map((row) => `<tr>${row.map((cell) => `<td>${inline(cell)}</td>`).join("")}</tr>`)
        .join("");
      out.push(`<table><thead><tr>${head}</tr></thead><tbody>${body}</tbody></table>`);
      continue;
    }

    // Blockquote (rendered as a callout, not nested card syntax).
    if (/^\s*>/.test(line)) {
      const body = [];
      while (i < lines.length && /^\s*>/.test(lines[i])) {
        body.push(lines[i].replace(/^\s*>\s?/, ""));
        i += 1;
      }
      out.push(`<blockquote>${markdownToHtml(body.join("\n"))}</blockquote>`);
      continue;
    }

    // Lists.
    if (/^\s*([-*+]|\d+[.)])\s+/.test(line)) {
      const ordered = /^\s*\d+[.)]\s+/.test(line);
      const items = [];
      while (i < lines.length && /^\s*([-*+]|\d+[.)])\s+/.test(lines[i])) {
        const text = lines[i].replace(/^\s*([-*+]|\d+[.)])\s+/, "");
        items.push(`<li>${inline(text)}</li>`);
        i += 1;
      }
      const tag = ordered ? "ol" : "ul";
      out.push(`<${tag}>${items.join("")}</${tag}>`);
      continue;
    }

    // Standalone figure placeholder.
    const figure = line.trim().match(/^<!--svg:(\d+)-->$/);
    if (figure) {
      out.push(`\u0000svg:${figure[1]}\u0000`);
      i += 1;
      continue;
    }

    // Paragraph: consecutive non-blank lines.
    const para = [];
    while (
      i < lines.length &&
      lines[i].trim() !== "" &&
      !/^(#{1,6})\s/.test(lines[i]) &&
      !/^\s*(```|~~~)/.test(lines[i]) &&
      !/^\s*>/.test(lines[i]) &&
      !/^\s*([-*+]|\d+[.)])\s+/.test(lines[i])
    ) {
      para.push(lines[i]);
      i += 1;
    }
    out.push(`<p>${inline(para.join("\n")).replace(/\n/g, "<br>")}</p>`);
  }

  return out.join("\n");
}

function splitRow(line) {
  return line
    .trim()
    .replace(/^\|/, "")
    .replace(/\|$/, "")
    .split("|")
    .map((cell) => cell.trim());
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/**
 * Renders one card side.
 * @param {string} markdown  stored card markdown (already free of blockquote markers)
 * @param {string[]} svgs    the card's `<svg>…</svg>` strings, in document order
 * @returns {string} HTML
 */
export function render(markdown, svgs = []) {
  const { markdown: protectedMd, spans } = extractMath(markdown ?? "");
  const list = Array.isArray(svgs) ? svgs : [];
  const html = markdownToHtml(protectedMd)
    // Figures are injected after Markdown so their markup is never escaped. A missing
    // figure is dropped: the placeholder sentinel must never reach the page, where it
    // would show up as literal `svg:0` text.
    .replace(/\u0000svg:(\d+)\u0000/g, (whole, idx) => list[Number(idx)] ?? "");
  return restoreMath(html, spans);
}
