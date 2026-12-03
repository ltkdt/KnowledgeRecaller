# PLAN.md — KnowledgeRecaller

Rust + Tauri 2 flashcard app: reads a Markdown knowledge base (math `$...$`, inline SVG), stores locally in SQLite, schedules reviews with FSRS. Targets desktop Linux and Android APK. Every phase has a testable output; do not advance until the current phase passes.

## Tech stack

- Backend: Rust 2021, Tauri 2. Frontend (WebView): vanilla HTML/CSS/TS + KaTeX + inline SVG.
- Markdown: `pulldown-cmark`. DB: SQLite via `rusqlite` (bundled). SRS: FSRS in `srs` module.
- Mobile: `tauri-cli` + Android SDK/NDK + JDK 17. Tests: `cargo test` + CLI bins.

## Structure

```
KnowledgeRecaller/
├── PLAN.md  README.md  Memory.md
├── Cargo.toml
├── src-tauri/{tauri.conf.json, src/}
│   └── src/{main.rs, parser/, db/, srs/, bin/{import.rs, review.rs}}
├── web/            # WebView UI: index.html, css/, js/
├── docs_EN/  docs_VN/   samples/  tests/  gallery/
```

Status: Phases 0–4 are done. The window opens via `cargo tauri dev` with the Coastal
Breeze theme (`gallery/phase0-tauri-dev.png`); `parser`, `db` and the library/study UI
exist, guarded by 39 Rust tests and 19 `node --test` UI tests; `import --dry-run` /
`import` work against `samples/ram-8086.md` and `samples/DTTT1 mô hình nhỏ.md`.

Layout note: the repo root is a Cargo workspace whose only member is `src-tauri/`
(the `knowledge_recaller` lib, the `knowledge-recaller` Tauri bin and the `import`
bin). Rust integration tests live in `src-tauri/tests/` and must resolve samples as
`$CARGO_MANIFEST_DIR/../samples/…`. Parser grammar: `docs_EN/parser.md`.

Database path: the app uses Tauri's app-data dir
(`~/.local/share/dev.knowledgerecaller.app/knowledge_recaller.db` on Linux). The
`import` CLI uses `$KNOWLEDGE_RECALLER_DATA` if set, otherwise
`$XDG_DATA_HOME/knowledge-recaller/`, so point it at the app dir to study imported
cards.

## Phases

| # | Content | Testable output |
|---|---|---|
| 0 | Tauri 2 scaffold, window on Linux, Coastal Breeze theme | **done** — `cargo tauri dev` opens an 1100×780 window; `gallery/phase0-tauri-dev.png`; `app_info` IPC verified |
| 1 | `parser`: .md → cards; detect `Question #n`/`Answer #n`, `$...$`, `<svg>` | **done** — `cargo test` passes (19 parser tests); `cargo run --bin import -- samples/ram-8086.md --dry-run` lists 2 cards |
| 2 | `db`: schema (decks, cards, srs_state), import + query | **done** — `cargo test` passes (5 DB tests); `.db` created at the CLI data path |
| 3 | Study UI: render front/back, KaTeX math, SVG figures | **done** — verified on screen; `node --test web/test` guards the screens |
| 4 | Library UI: choose a deck, open and import a `.md` from disk | **done** — library lists decks with card counts, **Delete** (with confirm) drops a deck and its history, **Import .md** opens the native picker; verified on screen and in `web/test` |
| 5 | `srs` (FSRS) + Again/Hard/Good/Easy flow, history in DB | scheduling unit tests; review 10 cards, records in DB |
| 6 | Review mode: render source .md exactly like Obsidian | `cargo run --bin review -- samples/ram-8086.md` shows correct HTML |
| 7 | Re-import on .md change, preserve history via card hash | edit sample, re-import, srs_state preserved |
| 8 | Android: `tauri android build` → `.apk`, install via USB debugging | app runs on phone; study, SVG, math all work |

## Phase 4 — library UI (new)

Today cards only reach the app through the `import` CLI, and `study_cards` returns every
card from every deck as one flat list. Phase 4 gives the app its own entry point.

- **File picker**: `tauri-plugin-dialog` (stable 2.9) shows the native Open dialog
  filtered to `*.md`; `tauri-plugin-fs` (stable 2.8) then reads that path, because a
  desktop path is not portable to Android's `content://` SAF URIs. The JS side reads
  the bytes and passes them to an `import_file(path, text)` command, so parsing and DB
  writes stay in Rust on the existing `parser` → `db::import_deck` path (no new parsing
  logic; the CLI and the app must share it, per Phase 7's hash rules).
- Keep the plugin footprint thin: the plugins only pick and read; they never parse or
  touch SQLite.
- **Deck picker**: a library screen listing decks from `db::decks()` (already implemented
  and tested) with live card counts; selecting a deck scopes study to it, so
  `all_cards()` gains a `deck_id` variant.
- **Navigation**: library → study → back. The window keeps its current single-page
  shell; screens are toggled in `web/js/`, not separate windows.
- Re-importing an already-open file must report new/updated/kept/orphaned counts in the
  UI, reusing `ImportReport`.

Out of scope here: FSRS buttons (Phase 5), review mode (Phase 6), file watching (Phase 7),
Android file access (Phase 8).

## Markdown conventions (ground truth, app read-only)

- `#`–`####`: headings, no cards. Card = consecutive blockquotes: `> **Question #n ...**` (front), `> **Answer #n ...**` (back).
- Math: `$...$` / `$$...$$`. Figures: inline `<svg>...</svg>`.
- Full grammar, card identity and hashing rules: `docs_EN/parser.md` (`docs_VN/parser.md` mirrors it).

## Palette: Coastal Breeze

`#2A9D8F` teal · `#F1FAEE` background · `#F9C74F` accent · `#E76F51` coral · `#264653` text/dark — applied in `web/css/theme.css`.
