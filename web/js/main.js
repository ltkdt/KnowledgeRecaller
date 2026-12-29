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
  viewBySubject: document.getElementById("view-by-subject"),
  deckList: document.getElementById("deck-list"),
  subjectGroups: document.getElementById("subject-groups"),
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
  bookmark: document.getElementById("bookmark"),
  bookmarkLabel: document.getElementById("bookmark-label"),
  bookmarkView: document.getElementById("bookmark-view"),
  bookmarkViewLabel: document.getElementById("bookmark-view-label"),
  prev: document.getElementById("prev"),
  next: document.getElementById("next"),
};

const state = {
  decks: [],
  subjects: [],
  viewBySubject: false,
  openMenuDeckId: null,
  subjectPanelDeckId: null,
  deckId: null,
  cards: [],
  index: 0,
  flipped: false,
  // Section whose statement is currently in the problem card, so it is re-rendered
  // only when the section changes.
  problemSection: null,
  // The full deck, kept so leaving the bookmarks view restores the same position.
  allCards: [],
  // True while the bookmarks view is showing only bookmarked cards. The list stays in
  // file order, so stepping through it is still sequential.
  bookmarksOnly: false,
  // Card the reader was on when they entered the bookmarks view, so toggling back
  // returns there instead of stranding them on whatever bookmark they browsed to.
  returnToCardId: null,
};

/** The card currently on screen, or undefined when the view is empty. */
function currentCard() {
  return state.cards[state.index];
}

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

const SETTINGS_ICON_SVG =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" ' +
  'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' +
  '<circle cx="12" cy="12" r="3"></circle>' +
  '<path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06' +
  'a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09' +
  'a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06' +
  'a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09' +
  'a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06' +
  'a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09' +
  'a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06' +
  'a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09' +
  'a1.65 1.65 0 0 0-1.51 1z"></path></svg>';

function closeDeckMenu() {
  state.openMenuDeckId = null;
  state.subjectPanelDeckId = null;
}

function formatImportSummary(verb, summary) {
  const parts = [`${verb} “${summary.deck_name}”: ${summary.card_count} card(s)`];
  parts.push(
    `${summary.new} new, ${summary.updated} updated, ${summary.kept} kept` +
      (summary.orphaned ? `, ${summary.orphaned} orphaned` : ""),
  );
  if (summary.warnings) parts.push(`${summary.warnings} warning(s)`);
  return parts.join(" — ");
}

function buildDeckRow(deck) {
  const li = document.createElement("li");
  li.className = "deck";

  const button = document.createElement("button");
  button.type = "button";
  button.className = "deck-button";
  button.addEventListener("click", () => {
    closeDeckMenu();
    openDeck(deck.id);
  });

  const meta = document.createElement("span");
  meta.className = "deck-meta";

  const name = document.createElement("span");
  name.className = "deck-name";
  name.textContent = deck.name;
  meta.append(name);

  if (!state.viewBySubject && deck.subject_name) {
    const badge = document.createElement("span");
    badge.className = "deck-subject-badge";
    badge.textContent = deck.subject_name;
    meta.append(badge);
  }

  const count = document.createElement("span");
  count.className = "deck-count";
  count.textContent = `${deck.card_count} card${deck.card_count === 1 ? "" : "s"}`;

  button.append(meta, count);

  const actions = document.createElement("div");
  actions.className = "deck-actions";

  const menuOpen = state.openMenuDeckId === deck.id;
  const settingsBtn = document.createElement("button");
  settingsBtn.type = "button";
  settingsBtn.className = "deck-settings";
  settingsBtn.innerHTML = SETTINGS_ICON_SVG;
  settingsBtn.title = `Settings for “${deck.name}”`;
  settingsBtn.setAttribute("aria-label", `Settings for ${deck.name}`);
  settingsBtn.setAttribute("aria-haspopup", "menu");
  settingsBtn.setAttribute("aria-expanded", menuOpen ? "true" : "false");
  settingsBtn.addEventListener("click", (event) => {
    event?.stopPropagation?.();
    if (state.openMenuDeckId === deck.id) {
      closeDeckMenu();
    } else {
      state.openMenuDeckId = deck.id;
      state.subjectPanelDeckId = null;
    }
    renderDecks();
  });

  const menu = document.createElement("div");
  menu.className = "deck-menu";
  menu.setAttribute("role", "menu");
  menu.hidden = !menuOpen;
  menu.addEventListener("click", (event) => event?.stopPropagation?.());

  // 1. Add to subject
  const subjectOpen = menuOpen && state.subjectPanelDeckId === deck.id;
  const addToSubjectBtn = document.createElement("button");
  addToSubjectBtn.type = "button";
  addToSubjectBtn.className = "deck-menu-item";
  addToSubjectBtn.textContent = "Add to subject";
  addToSubjectBtn.setAttribute("role", "menuitem");
  addToSubjectBtn.setAttribute("aria-expanded", subjectOpen ? "true" : "false");
  addToSubjectBtn.addEventListener("click", () => {
    state.subjectPanelDeckId = subjectOpen ? null : deck.id;
    renderDecks();
  });

  const subjectPanel = document.createElement("div");
  subjectPanel.className = "deck-subject-panel";
  subjectPanel.hidden = !subjectOpen;

  const select = document.createElement("select");
  select.className = "deck-subject-select";
  select.setAttribute("aria-label", `Subject for ${deck.name}`);

  const noneOpt = document.createElement("option");
  noneOpt.value = "";
  noneOpt.textContent = "— No subject —";
  noneOpt.selected = deck.subject_id == null;
  select.append(noneOpt);

  for (const subject of state.subjects) {
    const opt = document.createElement("option");
    opt.value = String(subject.id);
    opt.textContent = subject.name;
    opt.selected = deck.subject_id === subject.id;
    select.append(opt);
  }
  select.addEventListener("change", () => {
    const raw = select.value;
    assignDeckSubject(deck, raw ? Number(raw) : null);
  });

  const newRow = document.createElement("div");
  newRow.className = "deck-subject-new";

  const newInput = document.createElement("input");
  newInput.type = "text";
  newInput.className = "deck-subject-input";
  newInput.placeholder = "New subject…";
  newInput.setAttribute("aria-label", "New subject name");
  newInput.addEventListener("keydown", (event) => {
    if (event.code === "Enter") {
      event.preventDefault();
      createAndAssignSubject(deck, newInput.value);
    }
  });

  const addBtn = document.createElement("button");
  addBtn.type = "button";
  addBtn.className = "deck-subject-add";
  addBtn.textContent = "Add";
  addBtn.addEventListener("click", () => createAndAssignSubject(deck, newInput.value));

  newRow.append(newInput, addBtn);
  subjectPanel.append(select, newRow);

  // 2. Update
  const updateBtn = document.createElement("button");
  updateBtn.type = "button";
  updateBtn.className = "deck-menu-item";
  updateBtn.textContent = "Update";
  updateBtn.setAttribute("role", "menuitem");
  const canUpdate = deck.file_exists !== false && Boolean(deck.path);
  updateBtn.disabled = !canUpdate;
  updateBtn.title = canUpdate
    ? "Reload content from source Markdown file"
    : "Source file not found at original path";
  updateBtn.addEventListener("click", () => updateDeck(deck));

  // 3. Delete
  const deleteBtn = document.createElement("button");
  deleteBtn.type = "button";
  deleteBtn.className = "deck-menu-item deck-menu-delete";
  deleteBtn.textContent = "Delete";
  deleteBtn.setAttribute("role", "menuitem");
  deleteBtn.title = `Delete “${deck.name}” and its review history`;
  deleteBtn.setAttribute("aria-label", `Delete ${deck.name}`);
  deleteBtn.addEventListener("click", () => deleteDeck(deck));

  menu.append(addToSubjectBtn, subjectPanel, updateBtn, deleteBtn);
  actions.append(settingsBtn, menu);
  li.append(button, actions);
  return li;
}

function groupDecksBySubject(decks) {
  const bySubject = new Map();
  const unsorted = [];

  for (const deck of decks) {
    if (deck.subject_id == null || !deck.subject_name) {
      unsorted.push(deck);
      continue;
    }
    let group = bySubject.get(deck.subject_id);
    if (!group) {
      group = { name: deck.subject_name, decks: [] };
      bySubject.set(deck.subject_id, group);
    }
    group.decks.push(deck);
  }

  const groups = [...bySubject.values()].sort((a, b) =>
    a.name.localeCompare(b.name, undefined, { sensitivity: "base" }),
  );
  if (unsorted.length > 0) {
    groups.push({ name: "Unsorted", decks: unsorted });
  }
  return groups;
}

function renderDecks() {
  el.viewBySubject.classList.toggle("is-active", state.viewBySubject);
  el.viewBySubject.setAttribute("aria-pressed", state.viewBySubject ? "true" : "false");

  if (state.viewBySubject) {
    el.deckList.hidden = true;
    el.deckList.replaceChildren();
    el.subjectGroups.hidden = false;
    const groups = groupDecksBySubject(state.decks);
    el.subjectGroups.replaceChildren(
      ...groups.map((group) => {
        const section = document.createElement("section");
        section.className = "subject-group";

        const head = document.createElement("div");
        head.className = "subject-group-head";

        const title = document.createElement("h3");
        title.className = "subject-group-title";
        title.textContent = group.name;

        const count = document.createElement("span");
        count.className = "subject-group-count";
        count.textContent = `${group.decks.length}`;

        head.append(title, count);

        const list = document.createElement("ul");
        list.className = "deck-list";
        list.replaceChildren(...group.decks.map(buildDeckRow));

        section.append(head, list);
        return section;
      }),
    );
  } else {
    el.subjectGroups.hidden = true;
    el.subjectGroups.replaceChildren();
    el.deckList.hidden = false;
    el.deckList.replaceChildren(...state.decks.map(buildDeckRow));
  }

  const hasDecks = state.decks.length > 0;
  el.libraryHint.textContent = hasDecks
    ? "Select a deck to study, or open another Markdown file."
    : "No decks yet — open a Markdown file to import it.";
}

function toggleViewBySubject() {
  state.viewBySubject = !state.viewBySubject;
  closeDeckMenu();
  renderDecks();
}

async function assignDeckSubject(deck, subjectId) {
  try {
    await invoke("set_deck_subject", { deckId: deck.id, subjectId });
    closeDeckMenu();
    await refreshDecks();
    if (subjectId == null) {
      note(`Removed “${deck.name}” from its subject.`);
    } else {
      const subject = state.subjects.find((s) => s.id === subjectId);
      note(`Added “${deck.name}” to “${subject?.name ?? "subject"}”.`);
    }
  } catch (err) {
    note(String(err?.message ?? err), true);
  }
}

async function createAndAssignSubject(deck, rawName) {
  const name = (rawName ?? "").trim();
  if (!name) {
    note("Enter a subject name first.", true);
    return;
  }
  try {
    const subject = await invoke("create_subject", { name });
    await invoke("set_deck_subject", { deckId: deck.id, subjectId: subject.id });
    closeDeckMenu();
    await refreshDecks();
    note(`Added “${deck.name}” to “${subject.name}”.`);
  } catch (err) {
    note(String(err?.message ?? err), true);
  }
}

async function updateDeck(deck) {
  if (deck.file_exists === false || !deck.path) return;
  closeDeckMenu();
  renderDecks();
  try {
    const summary = await invoke("update_deck", { deckId: deck.id });
    await refreshDecks();
    note(formatImportSummary("Updated", summary));
  } catch (err) {
    await refreshDecks();
    note(String(err?.message ?? err), true);
  }
}

/**
 * Deleting a deck is destructive and irreversible (cards and review history go), so it
 * always asks first and names the deck in the question.
 */
async function deleteDeck(deck) {
  closeDeckMenu();
  // A hidden screen must not keep a dead deck on display; land on the library first.
  if (!el.study.hidden || !el.error.hidden) backToLibrary();

  const confirmed = globalThis.confirm(
    `Delete “${deck.name}”?\n\n` +
      `This removes its ${deck.card_count} card(s) and their review history from the ` +
      `library. The Markdown file on disk is not touched, so you can import it again.`,
  );
  if (!confirmed) {
    renderDecks();
    return;
  }

  try {
    await invoke("delete_deck", { deckId: deck.id });
    await refreshDecks();
    note(`Deleted “${deck.name}”.`);
  } catch (err) {
    note(String(err?.message ?? err), true);
  }
}

async function refreshDecks() {
  const [decks, subjects] = await Promise.all([
    invoke("list_decks"),
    invoke("list_subjects"),
  ]);
  state.decks = decks ?? [];
  state.subjects = subjects ?? [];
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

    // An import invalidates whatever deck was being studied, so land on the library
    // (that is also where the summary note lives).
    closeDeckMenu();
    await refreshDecks();
    state.cards = [];
    state.deckId = null;
    show(el.library);
    note(formatImportSummary("Imported", summary));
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

/**
 * Reflects the current card's bookmark state on the toolbar: filled star and a filled
 * background when bookmarked, an outline and neutral surface when not.
 */
function renderBookmarkControls(card) {
  const on = Boolean(card?.bookmark);
  el.bookmark.classList.toggle("is-bookmarked", on);
  el.bookmark.setAttribute("aria-pressed", on ? "true" : "false");
  el.bookmarkLabel.textContent = on ? "Bookmarked" : "Bookmark";
  el.bookmark.disabled = !card;

  // The view toggle only makes sense while the deck has bookmarks.
  const total = state.allCards.filter((c) => c.bookmark).length;
  el.bookmarkView.disabled = total === 0 && !state.bookmarksOnly;
  el.bookmarkView.classList.toggle("is-active", state.bookmarksOnly);
  el.bookmarkView.setAttribute("aria-pressed", state.bookmarksOnly ? "true" : "false");
  el.bookmarkViewLabel.textContent = state.bookmarksOnly
    ? `All cards (${state.allCards.length})`
    : `Bookmarks (${total})`;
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
  renderBookmarkControls(card);

  el.prev.disabled = state.index === 0;
  el.next.disabled = state.index >= state.cards.length - 1;

  if (!state.cards.length) {
    el.progress.textContent = "no bookmarks yet";
    el.questionCard.hidden = true;
    el.card.hidden = true;
    el.problemCard.hidden = true;
  }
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
  if (next < 0 || next >= state.cards.length) return false;
  state.index = next;
  renderCard();
  return true;
}

// Press-and-hold repeat for Previous / Next: waits briefly so a normal tap still
// moves one card, then accelerates through the deck until released or at an end.
const HOLD_INITIAL_DELAY_MS = 350;
const HOLD_START_INTERVAL_MS = 180;
const HOLD_MIN_INTERVAL_MS = 55;
const HOLD_ACCEL_FACTOR = 0.85;

let holdTimer = null;
let holdSuppressClick = false;

function stopHoldStep() {
  if (holdTimer !== null) {
    clearTimeout(holdTimer);
    holdTimer = null;
  }
}

function bindHoldStep(button, delta) {
  button.addEventListener("pointerdown", (event) => {
    if (button.disabled) return;
    if (event?.button !== undefined && event.button !== 0) return;

    stopHoldStep();
    holdSuppressClick = false;
    let interval = HOLD_START_INTERVAL_MS;

    const tick = () => {
      if (button.disabled || !step(delta)) {
        stopHoldStep();
        return;
      }
      holdSuppressClick = true;
      interval = Math.max(HOLD_MIN_INTERVAL_MS, Math.round(interval * HOLD_ACCEL_FACTOR));
      holdTimer = setTimeout(tick, interval);
    };

    holdTimer = setTimeout(tick, HOLD_INITIAL_DELAY_MS);
  });

  button.addEventListener("pointerup", stopHoldStep);
  button.addEventListener("pointercancel", () => {
    stopHoldStep();
    holdSuppressClick = false;
  });
  button.addEventListener("pointerleave", () => {
    stopHoldStep();
    holdSuppressClick = false;
  });

  button.addEventListener("click", () => {
    if (holdSuppressClick) {
      holdSuppressClick = false;
      return;
    }
    step(delta);
  });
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
    state.allCards = cards;
    state.cards = cards;
    state.bookmarksOnly = false;
    state.returnToCardId = null;
    state.index = 0;
    show(el.study);
    renderCard();
  } catch (err) {
    fail(err);
  }
}

function backToLibrary() {
  stopHoldStep();
  holdSuppressClick = false;
  state.cards = [];
  state.allCards = [];
  state.bookmarksOnly = false;
  state.returnToCardId = null;
  state.deckId = null;
  state.problemSection = null;
  el.problemCard.hidden = true;
  el.questionCard.hidden = true;
  el.card.hidden = true;
  show(el.library);
}

/**
 * Toggles the bookmark on the visible card. The backend returns the stored state, so the
 * UI never drifts from the database if two windows or a failed write race.
 */
async function toggleBookmark() {
  const card = currentCard();
  if (!card) return;

  const wanted = !card.bookmark;
  try {
    const stored = await invoke("set_bookmark", { cardId: card.id, bookmarked: wanted });
    // Update both the visible card and the deck copy the bookmark counter reads.
    card.bookmark = stored;
    const original = state.allCards.find((c) => c.id === card.id);
    if (original) original.bookmark = stored;

    renderBookmarkControls(card);

    // In the bookmarks view, un-bookmarking a card removes it from the list; stay on a
    // sensible neighbour instead of leaving a blank screen.
    if (state.bookmarksOnly && !stored) {
      state.cards.splice(state.index, 1);
      if (!state.cards.length) {
        await showAllCards();
        return;
      }
      if (state.index >= state.cards.length) state.index = state.cards.length - 1;
      renderCard();
    }
  } catch (err) {
    note(String(err?.message ?? err), true);
  }
}

/** Switches to the bookmarks-only view, starting at the first bookmark. */
async function showBookmarks() {
  if (!state.allCards.some((c) => c.bookmark)) return;
  try {
    const cards = await invoke("study_cards", {
      deckId: state.deckId,
      bookmarkedOnly: true,
    });
    if (!cards.length) return;
    // Remember where the reader was; showAllCards uses it to put them back.
    state.returnToCardId = currentCard()?.id ?? null;
    state.cards = cards;
    state.bookmarksOnly = true;
    state.index = 0;
    state.problemSection = null;
    renderCard();
  } catch (err) {
    fail(err);
  }
}

/** Returns to the full deck, staying on the card the reader was looking at. */
async function showAllCards() {
  // Prefer the card the reader was on before entering the view; the bookmark they
  // browsed to is the fallback, and the top of the deck the last resort.
  const cardId = state.returnToCardId ?? currentCard()?.id;
  state.cards = state.allCards;
  state.bookmarksOnly = false;
  state.returnToCardId = null;
  const at = state.allCards.findIndex((c) => c.id === cardId);
  state.index = at === -1 ? 0 : at;
  state.problemSection = null;
  renderCard();
}

/** Flips between the full deck and the bookmarks-only view. */
async function toggleBookmarkView() {
  if (state.bookmarksOnly) await showAllCards();
  else await showBookmarks();
}

// ---------------------------------------------------------------------------
// Wiring
// ---------------------------------------------------------------------------

el.openFile.addEventListener("click", openFileDialog);
el.viewBySubject.addEventListener("click", toggleViewBySubject);
el.back.addEventListener("click", backToLibrary);
el.flip.addEventListener("click", flip);
el.bookmark.addEventListener("click", toggleBookmark);
el.bookmarkView.addEventListener("click", toggleBookmarkView);
bindHoldStep(el.prev, -1);
bindHoldStep(el.next, 1);

document.addEventListener("pointerup", stopHoldStep);
document.addEventListener("pointercancel", () => {
  stopHoldStep();
  holdSuppressClick = false;
});
globalThis.window?.addEventListener?.("blur", () => {
  stopHoldStep();
  holdSuppressClick = false;
});

document.addEventListener("click", () => {
  if (state.openMenuDeckId !== null) {
    closeDeckMenu();
    renderDecks();
  }
});

document.addEventListener("keydown", (event) => {
  // Escape closes an open settings menu first, otherwise leaves the current screen.
  if (event.code === "Escape") {
    if (state.openMenuDeckId !== null) {
      closeDeckMenu();
      renderDecks();
      return;
    }
    if (el.library.hidden) backToLibrary();
    return;
  }
  if (
    event.target instanceof HTMLElement &&
    event.target.closest("button, input, select")
  ) {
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
