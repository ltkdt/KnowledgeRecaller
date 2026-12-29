# KnowledgeRecaller

Flashcard app that reads a Markdown knowledge base directly (math via `$...$`, inline SVG circuit diagrams), stores data locally in SQLite, and schedules reviews with FSRS. Rust + Tauri 2; runs on Linux, ports to Android APK.

The `.md` files are ground truth: the app only reads them. Your agent writes/edits `.md`; the app imports them into the DB for study and display.

## Structure

The root `Cargo.toml` is a workspace; `src-tauri/` is its only member.

- `src-tauri/src/`: `parser/` (.md → cards, keeps math+SVG), `db/` (SQLite decks/cards/review state), `app.rs` (Tauri window + IPC commands), `lib.rs`, `main.rs`, `bin/import.rs` (import .md → DB). `srs/`, `bin/review.rs` still to come.
- `src-tauri/tauri.conf.json`, `src-tauri/icons/`: app config and icons.
- `src-tauri/tests/`: parser and DB integration suites.
- `web/`: vanilla HTML/CSS/JS in the WebView; KaTeX (vendored in `web/vendor/katex/`) and inline SVG render through the shared `js/render.js`.
- `samples/` sample .md · `docs_EN/` `docs_VN/` module docs · `gallery/` screenshots.
- `decks`: Author flashcard deck
## Development

```bash
cargo tauri dev                                   # open the app window
cargo test                                        # parser + DB suites (48 tests)
cargo run --bin import -- samples/ram-8086.md --dry-run   # list cards, no DB writes
cargo run --bin import -- samples/ram-8086.md              # write to SQLite
cargo run --bin review -- samples/ram-8086.md     # Phase 6, not built yet
```

The app and the CLI must agree on one database. The app uses Tauri's app-data dir
(`~/.local/share/dev.knowledgerecaller.app/` on Linux), so import with
`KNOWLEDGE_RECALLER_DATA=~/.local/share/dev.knowledgerecaller.app cargo run --bin import -- …`.

The app has its own library screen: it lists every imported deck with live card
counts, each row has a **Delete** button (confirm first, then the deck, its cards and
its review history are removed — the `.md` on disk is untouched), and **Import .md**
opens a native file picker (`tauri-plugin-dialog`), reads
the chosen file with `tauri-plugin-fs` (so the same path works for Android SAF URIs
later) and sends the text to the `import_file` command. The `import` CLI still exists
for dry runs and scripting.

Under the card canvas, a star button **bookmarks** the current card and a second
button switches to a bookmarks-only view. Bookmarks are stored in the `bookmarks`
table keyed by card id, so they survive a re-import of an unchanged file; the view is
a separate query that keeps file order, so paging through it is still sequential.
The view button shows the bookmark count and is disabled while the deck has none;
leaving the view returns to the card the reader was on.

`import` flags: `--dry-run`, `--db <path>`, `--prune` (delete orphaned cards). Default DB:
`$KNOWLEDGE_RECALLER_DATA`, else `$XDG_DATA_HOME/knowledge-recaller/`, else
`~/.local/share/knowledge-recaller/`, file `knowledge_recaller.db`.

## Build directory and launching

Cargo writes artifacts to `/mnt/storage/cargo-target/KnowledgeRecaller` instead of the
root disk, set by `.cargo/config.toml` (`[build] target-dir`). Nothing else needs to know:
`cargo`, `cargo test` and `tauri` all honour that file from the repo root.

`./run.sh` builds the desktop binary if needed and launches it. It uses Tauri's app-data
DB, so no environment variable is required:

```
./run.sh
```

The binary itself is at
`/mnt/storage/cargo-target/KnowledgeRecaller/debug/knowledge-recaller`; run it directly
to skip the incremental `cargo build` check (~0.3 s when nothing changed).

## Android build

Needs Android SDK + NDK + JDK 17, then `cargo tauri android build`.
APK: `src-tauri/gen/android/.../app-release.apk`; install via USB debugging.

## Theme

Coastal Breeze: `#2A9D8F` · `#F1FAEE` · `#F9C74F` · `#E76F51` · `#264653` (see `web/css/theme.css`).

## Module docs outline

`docs_EN/` and `docs_VN/` hold the same document set; `docs_EN/` is the source of truth.

| Module | Responsibility | Docs cover |
|---|---|---|
| `parser` | pulldown-cmark walk; group `Question #n`/`Answer #n` blockquotes into `Card { front_md, back_md, svg_blocks }`; carry the heading chain, the innermost heading's body (`problem`) with its own figures (`problem_svg`), and a `section` index so repeated `#### Đề bài` blocks stay distinct; hash card content so re-import keeps review history | card syntax, parse example, `bin import --dry-run` |
| `db` | schema `decks(id, path, name)`, `cards(id, deck_id, hash, front, back, svg, context, problem, problem_svg, section, due, state, ...)`; `delete_deck` / `forget_history`; DB in Tauri app-data dir | schema, migrations, read/write API |
| `srs` | FSRS: rating (Again/Hard/Good/Easy) → update `due`/`state` | formula/flow, scheduling unit tests |
| `web/` UI | screens: deck list → study (flip, 4 buttons) → review mode (re-render source .md); KaTeX with `$...$`/`$$...$$`; inline SVG; palette in `theme.css` | screen → Tauri command mapping, adding a screen |
| `bin/import.rs`, `bin/review.rs` | standalone CLIs: import to DB / render static HTML | usage, examples with `samples/` |
| — | (separate `docs_EN/parser.md`) card grammar, card identity and hashing rules used by Phases 1 and 6 | grammar reference, worked example on the sample |

Key design point (Phases 3 and 5): one renderer at `web/js/render.js` takes Markdown
(from DB or source file) → HTML + KaTeX + SVG, shared by study mode and review mode.

The study screen stacks three cards top to bottom: the **problem statement**
(`#### Đề bài`, with its own figures and math), the **question**, and the **answer**.
The question always stays on screen — flipping reveals or hides only the answer — so a
card is never answered out of context. The statement is shown for every card of its
section (re-rendered only when the section changes) and hidden for cards whose heading
has no body.
