// App controller: library (decks + import) and study (flip through one deck).
//
// Plugins do only two things: pick a file path (`dialog`) and read its bytes (`fs`,
// which resolves Android SAF URIs that std::fs cannot). Parsing and SQLite stay in
// Rust so the CLI and the app share one import path.

import { render } from "./render.js";

const core = globalThis.__TAURI__?.core;
const invoke = core?.invoke;
const dialog = globalThis.__TAURI_PLUGIN_DIALOG__;
const fs = globalThis.__TAURI_PLUGIN_FS__;

const el = {
  back: document.getElementById("back"),
  openFile: document.getElementById("open-file"),
  library: document.getElementById("library"),
  libraryHint: document.getElementById("library-hint"),
  deckList: document.getElementById("deck-list"),
  importNote: document.getElementById("import-note"),
  study: document.getElementById("study"),
  error: document.getElementById("error"),
  errorText: document.getElementById("error-text"),
  deckName: document.getElementById("deck-name"),
  progress: document.getElementById("progress"),
  context: document.getElementById("context"),
  problemCard: document.getElementById("problem-card"),
  problemBody: document.getElementById("problem-body"),
  questionCard: document.getElementById("question-card"),
  questionBody: document.getElementById("question-body"),
  cardKicker: document.getElementById("card-kicker"),
  card: document.getElementById("card"),
  cardNumber: document.getElementById("card-number"),
  cardTitle: document.getElementById("card-title"),
  front: document.getElementById("face-front"),
  faceBack: document.getElementById("face-back"),
  flip: document.getElementById("flip"),
  prev: document.getElementById("prev"),
  next: document.getElementById("next"),
};

const state = {
  decks: [],
  deckId: null,
  cards: [],
  index: 0,
  flipped: false,
  // Section whose statement is currently in the problem card, so it is re-rendered
  // only when the section changes.
  problemSection: null,
};

function show(section) {
  for (const node of [el.library, el.study, el.error]) node.hidden = node !== section;
  // The error screen also needs a way back, otherwise a failed import is a dead end.
  el.back.hidden = section === el.library;
  const studying = section === el.study;
  el.deckName.hidden = !studying;
  el.progress.hidden = !studying;
}

function fail(err) {
  el.errorText.textContent = String(err?.message ?? err);
  show(el.error);
}

function note(text, isError = false) {
  el.importNote.textContent = text;
  el.importNote.dataset.state = isError ? "error" : "ok";
  el.importNote.hidden = false;
}

// ---------------------------------------------------------------------------
// Library
// ---------------------------------------------------------------------------

function renderDecks() {
  el.deckList.replaceChildren(
    ...state.decks.map((deck) => {
      const li = document.createElement("li");
      li.className = "deck";

      const button = document.createElement("button");
      button.type = "button";
      button.className = "deck-button";
      button.addEventListener("click", () => openDeck(deck.id));

      const name = document.createElement("span");
      name.className = "deck-name";
      name.textContent = deck.name;

      const count = document.createElement("span");
      count.className = "deck-count";
      count.textContent = `${deck.card_count} card${deck.card_count === 1 ? "" : "s"}`;

      button.append(name, count);

      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "deck-delete";
      remove.textContent = "Delete";
      remove.title = `Delete “${deck.name}” and its review history`;
      remove.setAttribute("aria-label", `Delete ${deck.name}`);
      remove.addEventListener("click", () => deleteDeck(deck));

      li.append(button, remove);
      return li;
    }),
  );

  const hasDecks = state.decks.length > 0;
  el.libraryHint.textContent = hasDecks
    ? "Select a deck to study, or open another Markdown file."
    : "No decks yet — open a Markdown file to import it.";
}

/**
 * Deleting a deck is destructive and irreversible (cards and review history go), so it
 * always asks first and names the deck in the question.
 */
async function deleteDeck(deck) {
  // A hidden screen must not keep a dead deck on display; land on the library first.
  if (!el.study.hidden || !el.error.hidden) backToLibrary();

  const confirmed = globalThis.confirm(
    `Delete “${deck.name}”?\n\n` +
      `This removes its ${deck.card_count} card(s) and their review history from the ` +
      `library. The Markdown file on disk is not touched, so you can import it again.`,
  );
  if (!confirmed) return;

  try {
    await invoke("delete_deck", { deckId: deck.id });
    await refreshDecks();
    note(`Deleted “${deck.name}”.`);
  } catch (err) {
    note(String(err?.message ?? err), true);
  }
}

async function refreshDecks() {
  state.decks = await invoke("list_decks");
  renderDecks();
}

async function openFileDialog() {
  if (!dialog || !fs) {
    note("The dialog/fs plugins are unavailable in this context.", true);
    return;
  }
  try {
    const path = await dialog.open({
      multiple: false,
      directory: false,
      title: "Open a Markdown knowledge base",
      filters: [{ name: "Markdown", extensions: ["md", "markdown"] }],
    });
    if (!path) return; // cancelled

    const text = await fs.readTextFile(path);
    const summary = await invoke("import_file", { path, text });

    const parts = [`Imported “${summary.deck_name}”: ${summary.card_count} card(s)`];
    parts.push(
      `${summary.new} new, ${summary.updated} updated, ${summary.kept} kept` +
        (summary.orphaned ? `, ${summary.orphaned} orphaned` : ""),
    );
    if (summary.warnings) parts.push(`${summary.warnings} warning(s)`);

    // An import invalidates whatever deck was being studied, so land on the library
    // (that is also where the summary note lives).
    await refreshDecks();
    state.cards = [];
    state.deckId = null;
    show(el.library);
    note(parts.join(" — "));
  } catch (err) {
    show(el.library);
    note(String(err?.message ?? err), true);
  }
}

// ---------------------------------------------------------------------------
// Study
// ---------------------------------------------------------------------------

/**
 * Renders the heading chain as stacked headings that shrink with depth, which reads
 * like document outline rather than a `/`-joined path. Repeated trailing names (two
 * `#### Đề bài` sections) stay distinct because the section index is shown.
 */
function renderContext(context, section) {
  const nodes = context.map((text, i) => {
    const level = Math.min(i + 1, 6);
    const node = document.createElement(`h${level}`);
    node.className = `crumb crumb-${level}`;
    node.textContent = text;
    // The last heading is the innermost section; label it when needed.
    if (i === context.length - 1 && section > 1) {
      const badge = document.createElement("span");
      badge.className = "crumb-badge";
      badge.textContent = `§${section}`;
      node.append(badge);
    }
    return node;
  });
  el.context.replaceChildren(...nodes);
}

/**
 * True when this card opens a new problem section, i.e. it is the first card whose
 * `section` differs from the previous card's. Only used to decide whether the problem
 * card is a *new* statement, never whether to hide it: the statement stays on screen
 * for the whole section so a question is never read without its problem.
 */
function opensProblem(index) {
  const card = state.cards[index];
  if (!card) return false;
  if (!(card.problem ?? "").trim()) return false;
  const previous = state.cards[index - 1];
  return !previous || previous.section !== card.section;
}

/**
 * The `#### Đề bài` statement, shown above every card of its section. It renders
 * through the same Markdown pipeline as a card face, so its math and its own figures
 * work. Re-rendering is skipped while the section has not changed, so flipping through
 * a long section does not re-parse the same statement on every step.
 */
function renderProblem(card) {
  const text = (card.problem ?? "").trim();
  if (!text) {
    el.problemCard.hidden = true;
    el.problemBody.innerHTML = "";
    state.problemSection = null;
    return;
  }
  if (state.problemSection !== card.section) {
    el.problemBody.innerHTML = render(card.problem, card.problemSvg);
    state.problemSection = card.section;
  }
  el.problemCard.hidden = false;
}

/**
 * The question card: the prompt plus its figures. It stays on screen for as long as the
 * card is being answered, so the answer is never read out of context.
 */
function renderQuestion(card) {
  el.cardNumber.textContent = `#${card.number}`;
  el.cardTitle.textContent = card.title;
  el.questionBody.innerHTML = render(card.front, card.svg);
  el.questionCard.hidden = false;
}

/** The answer card: shows a prompt to reveal, then the answer once flipped. */
function renderAnswer(card) {
  el.faceBack.innerHTML = render(card.back, card.svg);

  state.flipped = false;
  el.card.dataset.side = "front";
  el.cardKicker.textContent = "Answer";
  el.front.textContent = "Try to recall the answer, then reveal it.";
  el.front.hidden = false;
  el.faceBack.hidden = true;
  el.flip.textContent = "Show answer";
  el.card.hidden = false;
}

/** Renders the whole study screen for the current card. */
function renderCard() {
  const card = state.cards[state.index];
  if (!card) return;

  el.deckName.textContent = card.deck;
  el.progress.textContent = `${state.index + 1} / ${state.cards.length}`;
  renderContext(card.context, card.section);

  renderProblem(card);
  renderQuestion(card);
  renderAnswer(card);

  el.prev.disabled = state.index === 0;
  el.next.disabled = state.index >= state.cards.length - 1;
}

function flip() {
  state.flipped = !state.flipped;
  el.card.dataset.side = state.flipped ? "back" : "front";
  el.cardKicker.textContent = state.flipped ? "Answer" : "Reveal";
  el.front.hidden = state.flipped;
  el.faceBack.hidden = !state.flipped;
  el.flip.textContent = state.flipped ? "Hide answer" : "Show answer";
}

function step(delta) {
  const next = state.index + delta;
  if (next < 0 || next >= state.cards.length) return;
  state.index = next;
  renderCard();
}

async function openDeck(deckId) {
  state.problemSection = null;
  try {
    const cards = await invoke("study_cards", { deckId });
    if (!cards.length) {
      note("That deck has no live cards; re-import its file.", true);
      return;
    }
    state.deckId = deckId;
    state.cards = cards;
    state.index = 0;
    show(el.study);
    renderCard();
  } catch (err) {
    fail(err);
  }
}

function backToLibrary() {
  state.cards = [];
  state.deckId = null;
  state.problemSection = null;
  el.problemCard.hidden = true;
  el.questionCard.hidden = true;
  el.card.hidden = true;
  show(el.library);
}

// ---------------------------------------------------------------------------
// Wiring
// ---------------------------------------------------------------------------

el.openFile.addEventListener("click", openFileDialog);
el.back.addEventListener("click", backToLibrary);
el.flip.addEventListener("click", flip);
el.prev.addEventListener("click", () => step(-1));
el.next.addEventListener("click", () => step(1));

document.addEventListener("keydown", (event) => {
  if (event.target instanceof HTMLElement && event.target.closest("button")) return;

  // Escape leaves whatever screen is open.
  if (event.code === "Escape") {
    if (el.library.hidden) backToLibrary();
    return;
  }
  if (el.study.hidden) return;
  if (event.code === "Space" || event.code === "Enter") {
    event.preventDefault();
    flip();
  } else if (event.code === "ArrowRight") {
    step(1);
  } else if (event.code === "ArrowLeft") {
    step(-1);
  }
});

async function start() {
  if (!invoke) {
    el.errorText.textContent =
      "This page is outside the app, so the backend is unavailable.";
    show(el.error);
    return;
  }

  try {
    await refreshDecks();
    show(el.library);
  } catch (err) {
    fail(err);
  }
}

start();
