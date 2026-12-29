# `parser` — card grammar and identity

Reference for Phase 1 (`.md` → cards) and Phase 7 (re-import preserves history).
Input files are read-only ground truth. Reference fixture: `samples/ram-8086.md`
(copied from `example_markdown/`), which exercises headings, two card pairs, inline
and display math, a GFM table inside a blockquote, and one large inline `<svg>`.

## 1. Document model

| Level | Field | Source |
|---|---|---|
| Deck | `decks(id, path, name)` | one `.md` file = one deck; `path` is the file path, `name` is the file stem, or the top `#` heading if `--title-from-heading` is set |
| Section | `cards.context` + `cards.section` | the chain of open `#`…`######` headings above the card, plus the index of that heading |
| Card | `cards(id, deck_id, hash, front, back, svg, context, problem, section, due, state, ...)` | one `Question #n` / `Answer #n` blockquote pair |

Headings never produce cards. A heading sets the `context` for the cards under it and
is rendered above the card face as one line per heading level, each at its own size
(`h1`…`h6`), so the card stays readable out of file order.

**Headings 1–3 are fixed per file** (subject → chapter → problem type) and carry no
card. **`#### Đề bài` / `#### Problem Statement`, and any deeper heading, may repeat**
any number of times under the same `###`. Each repeat is a separate problem with its
own `#1`…`#k` question numbering. In the fixture the two `#### Đề bài` blocks are
headings 4 and 5, so their cards carry `context` chains `[…, Đề bài]` and their
`section` values are `4` and `5`.

## 2. Card block grammar

A card is two consecutive top-level blockquotes, in this order:

```
> **Question #<n>: <title>**
>
> <front body — paragraphs, lists, tables, math, SVG>
                                            <- exactly one blank line
> **Answer #<n>: <title>**
>
> <back body>
```

Rules, in parse order:

1. **Pairing.** After a `Question #n` blockquote, the next top-level blockquote must
   start with `Answer #n` with the same `n`. Blank lines and non-blockquote content
   between them are allowed but ignored (they are not part of either side). If the next
   blockquote is missing, carries a different `n`, or is another `Question`, the
   question is reported as a warning and skipped — never emitted as a half card.
2. **Header line.** The first paragraph of each blockquote must be
   `**Question #<n>: <title>**` / `**Answer #<n>: <title>**`, bold, `<n>` a positive
   integer, title optional (`**Question #3**` is valid, then the title is empty).
   Whitespace around `:`, trailing `#`, and a trailing period are tolerated.
3. **Body.** Everything after the header line, inside the blockquote, is the card side
   and is stored as **Markdown source text with the blockquote marker stripped** —
   not converted to HTML. `front_md` and `back_md` are pure Markdown so the single
   renderer (`web/js/render.js`) handles them identically in study and review mode.
   Consecutive `>` lines keep their relative blank lines; a single `>` blank line
   between paragraphs becomes an empty line.
4. **Numbering.** `n` is a label only, not identity: it is displayed, and it **restarts
   at `#1` inside every heading block**, so `#1`/`#2` appear once per `Đề bài`. Repeated
   `n` is therefore normal and not warned about; `section` distinguishes the blocks and
   renumbering a card does not lose its history (see §4).
5. **Card order.** File order of the `Question` blockquote, used for first-import
   ordering only.
6. **Nesting.** A blockquote inside another blockquote is part of the enclosing side.
   Only top-level blockquotes are candidates.
7. **Problem statement.** The body of the innermost heading above a card (`#### Đề bài`)
   becomes that card's `problem`, blockquote-free Markdown. Cards under headings with no
   body get an empty `problem`. The study screen shows it as its own card above the
   question, for every card of the section, so a question is never read without its
   problem; `section` lets the screen re-render the statement only when the section
   changes.
8. **Files in the problem.** The statement is a full document section, not a caption, so
   it usually carries the figure or table the questions refer to. `<svg>` runs in it are
   extracted into **`problem_svg`** exactly like card figures, leaving `<!--svg:N-->`
   placeholders in `problem`. The two lists are independent: a placeholder in `problem`
   only ever resolves against `problem_svg`, never against a card's `svg`.

## 3. Content that must survive parsing

- **Math.** `$...$` and `$$...$$` stay byte-identical in `front_md`/`back_md`; no
  escaping or normalization is done in Rust. The fixture has `$A_0$`, `$n$`, and
  display math with `\\,`, `\\times`, `\\Rightarrow`, and `\\begin{cases}`.
  - Inline `$` must not be treated as currency: `$` followed by a space, and an
    unclosed `$` in a paragraph, is literal text (same rule as Obsidian).
  - `$$` blocks may be inside a blockquote and span lines; they are captured verbatim.
- **GFM tables.** Pipe tables inside a blockquote keep their column structure. The
  fixture's separator row is ragged (`|---|---|...|---|` with a column count that need
  not match the header); the parser must not reject the table over a ragged separator
  — pulldown-cmark's table parsing normalizes it, and the raw Markdown is stored
  unchanged anyway.
- **Inline SVG.** Any `<svg …>…</svg>` run is extracted into `svg` (a list, in the
  order found, preserving inner markup and attributes such as `viewBox`, `width`,
  `height`, `currentColor`, `text-decoration="overline"`, and `<tspan>`). Extraction
  is done on the raw text so both events and block-level `<svg>` are caught (the
  CommonMark HTML-block rules will otherwise split a long one-line `<svg>` across
  events unpredictably).
  - The SVG is removed from the rendered Markdown body and re-injected at the exact
    position it occupied, so study and review mode show the figure in place.
  - Every `<svg>` must be well-formed XML-parseable; a malformed one is a card
    warning with the SVG kept inline as literal text rather than dropped.
  - `currentColor` means the figure follows `web/css/theme.css` (`#264653` in light
    mode) — the SVG is never re-colored in Rust.
- **Code fences.** A fenced block (```` ``` ```` or `~~~`, with an optional language) works
  in **every** part of a card: the problem statement, the question and the answer. The
  fence markers survive parsing and `web/js/render.js` turns them into
  `<pre><code class="language-xx">`. Rules the renderer holds to:
  - Closing run must be at least as long as the opening one, so a ```` ```` ```` example
    can contain ```` ``` ````.
  - `$` inside a fence or an inline span is **never** math: shell (`$HOME`, `$?`) and
    make (`$(CC)`) snippets would otherwise be mangled.
  - Contents are HTML-escaped, never interpreted; four-space indented blocks are code too.
  - Text that looks like a card header inside a fence is never a card.

## 4. Card identity and hashing (Phase 7)

`hash` is what preserves review history across re-imports. Definition:

```
hash = blake3(
    normalize(front_md)        // strip comments, collapse trailing spaces,
    "\x00",                    // collapse 3+ newlines to 2, trim both ends
    normalize(back_md),
)
```

- **Excluded from the hash:** the `#n` label, the `Question`/`Answer` titles, the
  heading path, the SVG, the file path, and any whitespace-only difference.
- **Included:** the normalized Markdown of both sides. Editing a card's real content
  therefore produces a new card (history reset, by design), while renumbering, moving
  it under a different heading, or moving the file keeps the hash and therefore the
  `srs_state`. Titles are excluded too — but note the title line lives *inside* the
  blockquote, so the extractor must drop the header line before hashing, otherwise a
  title edit would change `front_md`/`back_md` and reset history. That trade-off is
  deliberate: title edits cost history, heading/number edits do not.
- **Collision scope:** within a deck (`deck_id`). Two byte-identical cards in one file
  collide; on import the second is skipped with a warning rather than stealing the
  first one's scheduling.
- **Import diff.** For each parsed card: hash not in DB → insert (new); hash present →
  update `front`/`back`/`svg`/`context` in place, leave `srs_state` untouched (kept);
  DB row whose hash is no longer produced → mark orphaned, keep `srs_state` but hide
  from study; orphans are purged only with an explicit `--prune` (Phase 7).

## 5. Output shapes

```rust
struct ParsedCard {
    number: u32,          // "#n" label, display only
    title_front: String,
    title_back: String,
    front_md: String,     // Markdown, blockquote markers stripped
    back_md: String,
    svg: Vec<String>,     // the card's own <svg>…</svg> runs (front then back)
    context: Vec<String>, // heading chain, e.g. ["Vi xử lý", "Chương ghép nối…", "…", "Đề bài"]
    problem: String,      // innermost heading's body, Markdown + <!--svg:N--> placeholders
    problem_svg: Vec<String>, // the problem's own <svg> runs, indexed by those placeholders
    section: u32,         // 1-based index of the heading block the card belongs to
    line: usize,          // 1-based source line of the Question header
}

struct ParseResult {
    deck_name: String,
    cards: Vec<ParsedCard>,
    warnings: Vec<Warning>, // unpaired/unclosed question, malformed SVG, unclosed $…$
}
```

`import --dry-run` prints one line per card — `#n  context  front[:60]  (math: k, svg: m)` —
then the warning list, then the totals. Exit code 0 even with warnings; non-zero only
on unreadable input or zero cards found.

## 6. Acceptance for Phase 1

On `samples/ram-8086.md` the parser must produce exactly **2** cards:

| # | context | front | back |
|---|---|---|---|
| 1 | Ghép nối RAM, ROM với vi xử lí / 8086 / Ghép nối RAM với 8086 cho biết địa chỉ bắt đầu, và giải mã dùng NAND gate / Đề bài | 1 paragraph, 2 inline `$…$` | 5 paragraphs: prose with `$A_0$…$D_{15}$`, one `$$…$$` block with `cases`, one 4-row × 12-column table, closing prose with `C7FFEh` |
| 2 | (same chain) | 1 paragraph (no math) | exactly 1 `<svg>` extracted, 1060×500 `viewBox`, body otherwise empty |

Zero warnings for the fixture. Re-importing an unmodified file is a no-op (both cards `kept`);
changing one word in Answer #1 yields one new card and one orphan.
