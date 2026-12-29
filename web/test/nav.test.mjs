// Navigation tests for web/js/main.js, run with `npm test` (node --test).
//
// The real main.js is loaded against a fake DOM built by parsing web/index.html, so
// element ids and initial `hidden` attributes match the shipped markup. Regressions
// covered: a duplicated `back` key in the element map (which silently pointed every
// back-button reference at the card's back face) and the missing return-to-library
// after an import.

import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const webDir = path.join(here, "..");
const html = fs.readFileSync(path.join(webDir, "index.html"), "utf8");

function makeEl(id, tag) {
  const el = {
    id,
    hidden: false,
    dataset: {},
    children: [],
    textContent: "",
    innerHTML: "",
    disabled: false,
    className: "",
    listeners: {},
    addEventListener(type, fn) {
      (this.listeners[type] ??= []).push(fn);
    },
    replaceChildren(...kids) {
      this.children = kids;
    },
    append(...kids) {
      this.children.push(...kids);
    },
    closest() {
      return null;
    },
    attributes: {},
    setAttribute(name, value) {
      this.attributes[name] = value;
    },
    getAttribute(name) {
      return this.attributes[name] ?? null;
    },
    click() {
      for (const fn of this.listeners.click ?? []) fn({ target: this, preventDefault() {} });
    },
  };

  // main.js toggles classes for the bookmark state, so the fake element needs a real
  // classList backed by `className`. `toggle(name, force)` follows the DOM contract:
  // an explicit `force` wins, otherwise the class is flipped.
  const has = (name) => el.className.split(/\s+/).filter(Boolean).includes(name);
  el.classList = {
    contains: has,
    add(name) {
      if (!has(name)) el.className = `${el.className} ${name}`.trim();
    },
    remove(name) {
      el.className = el.className
        .split(/\s+/)
        .filter((c) => c && c !== name)
        .join(" ");
    },
    toggle(name, force) {
      const on = force === undefined ? !has(name) : Boolean(force);
      if (on) el.classList.add(name);
      else el.classList.remove(name);
      return on;
    },
  };
  return el;
}

/** Loads main.js fresh with a stubbed Tauri API. */
async function loadApp({
  decks = [],
  subjects = [],
  cards = [],
  importSummary,
  updateSummary,
  failStudy = false,
  confirmAnswer = true,
} = {}) {
  const calls = [];
  const docListeners = {};
  const els = {};
  for (const m of html.matchAll(/<[a-z]+[^>]*id="([a-z-]+)"[^>]*>/g)) {
    els[m[1]] = makeEl(m[1]);
    els[m[1]].hidden = /\bhidden\b/.test(m[0]);
  }

  globalThis.document = {
    getElementById: (id) => els[id] ?? null,
    createElement: (tag) => makeEl(tag),
    addEventListener(type, fn) {
      (docListeners[type] ??= []).push(fn);
    },
  };
  globalThis.__TAURI__ = {
    core: {
      invoke: async (cmd, args) => {
        calls.push({ cmd, args });
        if (cmd === "list_decks") return decks;
        if (cmd === "list_subjects") return subjects;
        if (cmd === "create_subject") {
          const existing = subjects.find(
            (s) => s.name.toLowerCase() === args.name.trim().toLowerCase(),
          );
          if (existing) return existing;
          const created = { id: subjects.length + 10, name: args.name.trim() };
          subjects.push(created);
          return created;
        }
        if (cmd === "set_deck_subject") {
          const deck = decks.find((d) => d.id === args.deckId);
          if (!deck) return false;
          const subj = subjects.find((s) => s.id === args.subjectId);
          deck.subject_id = subj ? subj.id : null;
          deck.subject_name = subj ? subj.name : null;
          return true;
        }
        if (cmd === "update_deck") {
          return (
            updateSummary ?? {
              deck_id: args.deckId,
              deck_name: decks.find((d) => d.id === args.deckId)?.name ?? "d",
              card_count: 4,
              new: 1,
              updated: 0,
              kept: 3,
              orphaned: 0,
              warnings: 0,
            }
          );
        }
        if (cmd === "study_cards") {
          if (failStudy) throw new Error("boom");
          // The bookmarks view is a separate backend query in file order, not a filter.
          if (args?.bookmarkedOnly) return cards.filter((c) => c.bookmark);
          return cards;
        }
        if (cmd === "set_bookmark") {
          const card = cards.find((c) => c.id === args.cardId);
          if (!card) throw new Error(`no card ${args.cardId}`);
          card.bookmark = args.bookmarked;
          return card.bookmark;
        }
        if (cmd === "import_file") return importSummary;
        if (cmd === "delete_deck") {
          const at = decks.findIndex((d) => d.id === args.deckId);
          if (at === -1) return false;
          decks.splice(at, 1);
          return true;
        }
        return null;
      },
    },
  };
  // Deleting a deck must ask first; the answer is per-test.
  globalThis.confirm = () => confirmAnswer;
  globalThis.__TAURI_PLUGIN_DIALOG__ = { open: async () => "/kb/sample.md" };
  globalThis.__TAURI_PLUGIN_FS__ = { readTextFile: async () => "markdown" };

  const src = fs.readFileSync(path.join(webDir, "js/main.js"), "utf8").replace(
    /from "\.\/render\.js"/,
    `from ${JSON.stringify(path.join(webDir, "js/render.js").replace(/\\/g, "/"))}`,
  );
  const temp = path.join(webDir, "js", `__test-${Date.now()}-${Math.random()}.mjs`);
  fs.writeFileSync(temp, src);
  try {
    await import(`file://${temp}`);
  } finally {
    fs.unlinkSync(temp);
  }

  const settle = () => new Promise((r) => setTimeout(r, 60));
  await settle();

  const view = () =>
    ["library", "study", "error"].filter((id) => !els[id].hidden).join(",") || "none";

  return { els, view, settle, calls, docListeners };
}

// Field names mirror the camelCase JSON the backend sends (serde rename_all).
const card = (id, number, section, problem, extra = {}) => ({
  id,
  deck: "d",
  number,
  title: `q${number}`,
  front: `front ${number}`,
  back: `back ${number}`,
  svg: [],
  context: ["Subject", "Chapter", "Subtopic", "Đề bài"],
  problem,
  problemSvg: [],
  section,
  ...extra,
});

// Two problems: #1/#2 under section 4, then #1/#2 again under section 5.
const CARDS = [
  card(1, 1, 4, "Problem A with $x^2$"),
  card(2, 2, 4, "Problem A with $x^2$"),
  card(3, 1, 5, "Problem B"),
  card(4, 2, 5, "Problem B"),
];

const ONE_DECK = [{ id: 1, name: "d", path: "/x.md", card_count: 4 }];

test("the back button has exactly one click handler", async () => {
  const { els } = await loadApp({ decks: [] });
  assert.equal((els.back.listeners.click ?? []).length, 1);
});

test("the back button is hidden on the library screen", async () => {
  const { els, view } = await loadApp({ decks: [] });
  assert.equal(view(), "library");
  assert.equal(els.back.hidden, true);
});

// ---------------------------------------------------------------------------
// Study: problem (once per section), question (always), answer (on demand)
// ---------------------------------------------------------------------------

async function openStudy(opts = {}) {
  const app = await loadApp({ decks: ONE_DECK, cards: CARDS, ...opts });
  app.els["deck-list"].children[0].children[0].click();
  await app.settle();
  return app;
}

test("opening a deck shows study and reveals the back button", async () => {
  const { els, view } = await openStudy();
  assert.equal(view(), "study");
  assert.equal(els.back.hidden, false);
});

test("the question is visible straight away, with the problem above it", async () => {
  const { els } = await openStudy();
  assert.equal(els["problem-card"].hidden, false, "problem statement shown");
  assert.match(els["problem-body"].innerHTML, /Problem A/);

  assert.equal(els["question-card"].hidden, false, "question card is always shown");
  assert.equal(els["card-number"].textContent, "#1");
  assert.match(els["question-body"].innerHTML, /front 1/);
});

test("the answer stays hidden until the flip", async () => {
  const { els } = await openStudy();
  assert.equal(els.card.hidden, false, "the answer card is present");
  assert.equal(els["face-back"].hidden, true, "but its answer is not revealed");
  assert.equal(els.flip.textContent, "Show answer");
});

test("flipping reveals the answer and keeps the question on screen", async () => {
  const { els, view } = await openStudy();
  els.flip.click();

  assert.equal(els["face-back"].hidden, false);
  assert.match(els["face-back"].innerHTML, /back 1/);
  assert.equal(els.flip.textContent, "Hide answer");

  // The question card is untouched by the flip: that is the whole point.
  assert.equal(els["question-card"].hidden, false);
  assert.match(els["question-body"].innerHTML, /front 1/);
  assert.equal(els.back.hidden, false, "back button untouched by flip");
  assert.equal(view(), "study");
});

test("flipping back hides the answer again", async () => {
  const { els } = await openStudy();
  els.flip.click();
  els.flip.click();
  assert.equal(els["face-back"].hidden, true);
  assert.equal(els.flip.textContent, "Show answer");
  assert.equal(els["question-card"].hidden, false);
});

test("moving to the next card swaps the question and re-hides the answer", async () => {
  const { els } = await openStudy();
  els.flip.click(); // reveal #1
  els.next.click(); // move to #2

  assert.equal(els["card-number"].textContent, "#2", "question follows the card");
  assert.match(els["question-body"].innerHTML, /front 2/);
  assert.equal(els["face-back"].hidden, true, "the new answer starts hidden");
  assert.equal(els.flip.textContent, "Show answer");
});

test("holding Next slides through multiple cards and skips the trailing click", async () => {
  const manyCards = Array.from({ length: 8 }, (_, i) => card(i + 1, i + 1, 1, "P"));
  const { els } = await loadApp({
    decks: [{ id: 1, name: "d", path: "/x.md", card_count: manyCards.length }],
    cards: manyCards,
  });
  els["deck-list"].children[0].children[0].click();
  await new Promise((r) => setTimeout(r, 60));
  assert.equal(els.progress.textContent, "1 / 8");

  for (const fn of els.next.listeners.pointerdown ?? []) fn({ button: 0 });
  await new Promise((r) => setTimeout(r, 700));
  for (const fn of els.next.listeners.pointerup ?? []) fn({});
  const indexAfterRelease = Number(els.progress.textContent.split(" / ")[0]);
  assert.ok(indexAfterRelease >= 3, `expected hold to advance multiple cards, got ${indexAfterRelease}`);

  // The browser fires click right after pointerup; it must not advance an extra card.
  els.next.click();
  assert.equal(els.progress.textContent, `${indexAfterRelease} / 8`);
});

test("releasing Next before the hold delay behaves like a normal single click", async () => {
  const { els } = await openStudy();
  assert.equal(els.progress.textContent, "1 / 4");

  for (const fn of els.next.listeners.pointerdown ?? []) fn({ button: 0 });
  await new Promise((r) => setTimeout(r, 80));
  for (const fn of els.next.listeners.pointerup ?? []) fn({});
  els.next.click();
  assert.equal(els.progress.textContent, "2 / 4");

  await new Promise((r) => setTimeout(r, 400));
  assert.equal(els.progress.textContent, "2 / 4", "no delayed repeat after release");
});

test("the problem statement stays up through its whole section", async () => {
  const { els } = await openStudy();
  els.next.click(); // #2, same section 4
  assert.equal(els["problem-card"].hidden, false, "same problem still shown");
  assert.match(els["problem-body"].innerHTML, /Problem A/);

  els.next.click(); // #1 of section 5
  assert.equal(els["problem-card"].hidden, false);
  assert.match(els["problem-body"].innerHTML, /Problem B/);
  assert.equal(els["card-number"].textContent, "#1", "numbering restarts");
});

test("a card with no problem statement hides the problem card", async () => {
  const { els } = await loadApp({ decks: ONE_DECK, cards: [card(1, 1, 4, "")] });
  els["deck-list"].children[0].children[0].click();
  await new Promise((r) => setTimeout(r, 60));
  assert.equal(els["problem-card"].hidden, true);
  assert.equal(els["question-card"].hidden, false, "the question is still there");
});

test("the problem statement renders its own figures", async () => {
  const cards = [
    card(1, 1, 4, "Problem with a figure\n\n<!--svg:0-->", {
      problemSvg: ['<svg viewBox="0 0 10 10"></svg>'],
    }),
  ];
  const { els } = await loadApp({
    decks: [{ id: 1, name: "d", path: "/x.md", card_count: 1 }],
    cards,
  });
  els["deck-list"].children[0].children[0].click();
  await new Promise((r) => setTimeout(r, 60));
  assert.match(els["problem-body"].innerHTML, /<svg viewBox="0 0 10 10"><\/svg>/);
});

test("a missing figure leaves no placeholder text behind", async () => {
  // The backend sends camelCase keys; reading the wrong one used to leak "svg:0".
  const cards = [card(1, 1, 4, "Problem\n\n<!--svg:0-->")]; // no problem_svg at all
  const { els } = await loadApp({ decks: ONE_DECK, cards });
  els["deck-list"].children[0].children[0].click();
  await new Promise((r) => setTimeout(r, 60));
  assert.doesNotMatch(els["problem-body"].innerHTML, /svg:0/);
  assert.doesNotMatch(els["problem-body"].innerHTML, /<!--/);
});

test("the problem's figures are read from the camelCase key the backend sends", async () => {
  const cards = [
    card(1, 1, 4, "Problem\n\n<!--svg:0-->", {
      problemSvg: ['<svg id="from-backend"></svg>'],
    }),
  ];
  const { els } = await loadApp({ decks: ONE_DECK, cards });
  els["deck-list"].children[0].children[0].click();
  await new Promise((r) => setTimeout(r, 60));
  assert.match(els["problem-body"].innerHTML, /id="from-backend"/);
});

test("back returns to the library", async () => {
  const { els, view } = await openStudy();
  els.back.click();
  await new Promise((r) => setTimeout(r, 60));
  assert.equal(view(), "library");
  assert.equal(els.back.hidden, true);
  assert.equal(els.card.hidden, true, "study content is put away");
  assert.equal(els["question-card"].hidden, true);
  assert.equal(els["problem-card"].hidden, true);
});

test("importing returns to the library and reports counts", async () => {
  const { els, view, settle } = await loadApp({
    decks: [],
    importSummary: {
      deck_id: 1,
      deck_name: "sample",
      card_count: 2,
      new: 2,
      updated: 0,
      kept: 0,
      orphaned: 0,
      warnings: 0,
    },
  });
  els["open-file"].click();
  await settle();
  assert.equal(view(), "library");
  assert.match(els["import-note"].textContent, /2 new/);
});

test("a failed deck open shows the error screen with a way back", async () => {
  const { els, view, settle } = await loadApp({
    decks: [{ id: 1, name: "d", path: "/x.md", card_count: 1 }],
    failStudy: true,
  });
  els["deck-list"].children[0].children[0].click();
  await settle();
  assert.equal(view(), "error");
  assert.equal(els.back.hidden, false, "error screen is not a dead end");
});

test("the heading chain renders one element per heading, shrinking with depth", async () => {
  const { els } = await openStudy();
  const crumbs = els.context.children;
  assert.equal(crumbs.length, 4, "one node per heading");
  assert.equal(crumbs.flat().map((c) => c.id).join(","), "h1,h2,h3,h4");
  assert.equal(crumbs.flat()[3].textContent, "Đề bài");
});

// ---------------------------------------------------------------------------
// Library: settings menu (Add to subject, Update, Delete) & View by subject
// ---------------------------------------------------------------------------

function deckMenuParts(row) {
  const actions = row.children[1];
  const settingsBtn = actions.children[0];
  const menu = actions.children[1];
  const [addToSubjectBtn, subjectPanel, updateBtn, deleteBtn] = menu.children;
  const [select, newRow] = subjectPanel.children;
  const [newInput, addBtn] = newRow.children;
  return {
    actions,
    settingsBtn,
    menu,
    addToSubjectBtn,
    subjectPanel,
    select,
    newInput,
    addBtn,
    updateBtn,
    deleteBtn,
  };
}

test("every deck row offers a settings icon button with 3 menu options", async () => {
  const { els } = await loadApp({
    decks: [{ id: 1, name: "d", path: "/x.md", card_count: 4, file_exists: true }],
  });
  const row = els["deck-list"].children[0];
  assert.equal(row.children.length, 2, "deck button plus actions wrapper");

  const { settingsBtn, menu, addToSubjectBtn, updateBtn, deleteBtn } = deckMenuParts(row);
  assert.equal(settingsBtn.className, "deck-settings");
  assert.match(settingsBtn.innerHTML, /<svg /);
  assert.equal(menu.hidden, true, "menu starts closed");
  assert.equal(addToSubjectBtn.textContent, "Add to subject");
  assert.equal(updateBtn.textContent, "Update");
  assert.equal(updateBtn.disabled, false);
  assert.equal(deleteBtn.textContent, "Delete");

  settingsBtn.click();
  const opened = deckMenuParts(els["deck-list"].children[0]);
  assert.equal(opened.menu.hidden, false, "clicking gear opens menu");
  assert.equal(opened.settingsBtn.attributes["aria-expanded"], "true");
});

test("update is greyed out when the source file is missing", async () => {
  const { els, settle, calls } = await loadApp({
    decks: [{ id: 1, name: "d", path: "/moved.md", card_count: 4, file_exists: false }],
  });
  deckMenuParts(els["deck-list"].children[0]).settingsBtn.click();
  const { updateBtn } = deckMenuParts(els["deck-list"].children[0]);
  assert.equal(updateBtn.disabled, true);
  assert.match(updateBtn.title, /not found/i);

  updateBtn.click();
  await settle();
  assert.equal(calls.some((c) => c.cmd === "update_deck"), false);
});

test("clicking update refreshes the deck from its stored file path", async () => {
  const { els, settle, calls } = await loadApp({
    decks: [{ id: 1, name: "d", path: "/x.md", card_count: 4, file_exists: true }],
  });
  deckMenuParts(els["deck-list"].children[0]).settingsBtn.click();
  deckMenuParts(els["deck-list"].children[0]).updateBtn.click();
  await settle();

  const call = calls.find((c) => c.cmd === "update_deck");
  assert.ok(call, "update_deck was invoked");
  assert.equal(call.args.deckId, 1);
  assert.match(els["import-note"].textContent, /Updated/);
});

test("add to subject lets the user create a new subject and assign the deck", async () => {
  const decks = [{ id: 1, name: "d", path: "/x.md", card_count: 4, file_exists: true }];
  const subjects = [{ id: 1, name: "Physics" }];
  const { els, settle, calls } = await loadApp({ decks, subjects });

  deckMenuParts(els["deck-list"].children[0]).settingsBtn.click();
  deckMenuParts(els["deck-list"].children[0]).addToSubjectBtn.click();

  const panel = deckMenuParts(els["deck-list"].children[0]);
  assert.equal(panel.subjectPanel.hidden, false);
  assert.equal(panel.select.children.length, 2, "no-subject plus Physics");

  panel.newInput.value = "Electronics";
  panel.addBtn.click();
  await settle();

  assert.ok(calls.some((c) => c.cmd === "create_subject" && c.args.name === "Electronics"));
  assert.ok(calls.some((c) => c.cmd === "set_deck_subject" && c.args.deckId === 1));
  assert.equal(decks[0].subject_name, "Electronics");
  assert.match(els["import-note"].textContent, /Electronics/);
});

test("view by subject defaults to flat list and toggles grouped sections", async () => {
  const decks = [
    { id: 1, name: "Alpha", path: "/a.md", card_count: 2, subject_id: 2, subject_name: "Physics", file_exists: true },
    { id: 2, name: "Beta", path: "/b.md", card_count: 3, subject_id: null, subject_name: null, file_exists: true },
    { id: 3, name: "Gamma", path: "/c.md", card_count: 1, subject_id: 1, subject_name: "Electronics", file_exists: true },
  ];
  const { els } = await loadApp({
    decks,
    subjects: [
      { id: 1, name: "Electronics" },
      { id: 2, name: "Physics" },
    ],
  });

  assert.equal(els["deck-list"].hidden, false, "flat list is default");
  assert.equal(els["subject-groups"].hidden, true);

  els["view-by-subject"].click();
  assert.equal(els["deck-list"].hidden, true);
  assert.equal(els["subject-groups"].hidden, false);
  assert.equal(els["view-by-subject"].classList.contains("is-active"), true);

  const groupTitles = els["subject-groups"].children.map(
    (section) => section.children[0].children[0].textContent,
  );
  assert.deepEqual(groupTitles, ["Electronics", "Physics", "Unsorted"]);

  els["view-by-subject"].click();
  assert.equal(els["deck-list"].hidden, false);
  assert.equal(els["subject-groups"].hidden, true);
});

test("deleting a deck asks first and does nothing when dismissed", async () => {
  const { els, view, settle, calls } = await loadApp({
    decks: [...ONE_DECK],
    confirmAnswer: false,
  });
  deckMenuParts(els["deck-list"].children[0]).settingsBtn.click();
  deckMenuParts(els["deck-list"].children[0]).deleteBtn.click();
  await settle();
  assert.equal(calls.some((c) => c.cmd === "delete_deck"), false);
  assert.equal(view(), "library");
});

test("confirming the deletion removes the deck from the list", async () => {
  const { els, view, settle, calls } = await loadApp({ decks: [...ONE_DECK] });
  assert.equal(els["deck-list"].children.length, 1);

  deckMenuParts(els["deck-list"].children[0]).settingsBtn.click();
  deckMenuParts(els["deck-list"].children[0]).deleteBtn.click();
  await settle();

  const call = calls.find((c) => c.cmd === "delete_deck");
  assert.ok(call, "delete_deck was invoked");
  assert.equal(call.args.deckId, 1);
  assert.equal(els["deck-list"].children.length, 0, "the deck button is gone");
  assert.match(els["import-note"].textContent, /Deleted/);
  assert.equal(view(), "library");
});

test("deleting while studying returns to the library first", async () => {
  const { els, view } = await openStudy();
  assert.equal(view(), "study");
  deckMenuParts(els["deck-list"].children[0]).settingsBtn.click();
  deckMenuParts(els["deck-list"].children[0]).deleteBtn.click();
  await new Promise((r) => setTimeout(r, 60));
  assert.equal(view(), "library");
  assert.equal(els.card.hidden, true);
});

// ---------------------------------------------------------------------------
// Bookmarking a card, and the bookmarks-only view
// ---------------------------------------------------------------------------

// Cards are deck-scoped, so each test builds its own list to mutate.
const twoBookmarked = () => [
  card(1, 1, 4, "Problem A"),
  card(2, 2, 4, "Problem A", { bookmark: true }),
  card(3, 1, 5, "Problem B", { bookmark: true }),
  card(4, 2, 5, "Problem B"),
];
// A factory, not a shared array: the backend mock mutates the cards it is given.
const noBookmarks = () => [card(1, 1, 4, "Problem A"), card(2, 2, 4, "Problem A")];

async function openDeckWith(cards, opts = {}) {
  const app = await loadApp({
    decks: [{ id: 1, name: "d", path: "/x.md", card_count: cards.length }],
    cards,
    ...opts,
  });
  app.els["deck-list"].children[0].children[0].click();
  await app.settle();
  return app;
}

test("a card starts unbookmarked, with a neutral button", async () => {
  const { els } = await openDeckWith(noBookmarks());
  assert.equal(els.bookmark.classList.contains("is-bookmarked"), false);
  assert.equal(els["bookmark-label"].textContent, "Bookmark");
  assert.equal(els.bookmark.attributes["aria-pressed"], "false");
  assert.equal(els.bookmark.disabled, false);
});

test("bookmarking a card persists through the backend and recolours the button", async () => {
  const cards = noBookmarks();
  const { els, settle, calls } = await openDeckWith(cards);

  els.bookmark.click();
  await settle();

  const call = calls.find((c) => c.cmd === "set_bookmark");
  assert.ok(call, "set_bookmark was invoked");
  assert.equal(call.args.cardId, 1);
  assert.equal(call.args.bookmarked, true);

  assert.equal(els.bookmark.classList.contains("is-bookmarked"), true);
  assert.equal(els["bookmark-label"].textContent, "Bookmarked");
  assert.equal(els.bookmark.attributes["aria-pressed"], "true");
  assert.equal(cards[0].bookmark, true, "the backend state is what the UI shows");
});

test("bookmarking is reversible and the card keeps its flag when revisited", async () => {
  const cards = noBookmarks();
  const { els, settle } = await openDeckWith(cards);

  els.bookmark.click();
  await settle();
  els.next.click(); // #2 is not bookmarked
  assert.equal(els.bookmark.classList.contains("is-bookmarked"), false);

  els.prev.click(); // back to #1
  assert.equal(els.bookmark.classList.contains("is-bookmarked"), true, "still bookmarked");

  els.bookmark.click(); // un-bookmark
  await settle();
  assert.equal(els.bookmark.classList.contains("is-bookmarked"), false);
  assert.equal(cards[0].bookmark, false);
});

test("the view button is disabled while the deck has no bookmarks", async () => {
  const { els } = await openDeckWith(noBookmarks());
  assert.equal(els["bookmark-view"].disabled, true);
  assert.match(els["bookmark-view-label"].textContent, /Bookmarks \(0\)/);
});

test("the view button counts the bookmarks in the deck", async () => {
  const { els } = await openDeckWith(twoBookmarked());
  assert.equal(els["bookmark-view"].disabled, false);
  assert.equal(els["bookmark-view-label"].textContent, "Bookmarks (2)");
});

test("the bookmarks view shows only bookmarked cards, in file order", async () => {
  const { els, settle, calls } = await openDeckWith(twoBookmarked());

  els["bookmark-view"].click();
  await settle();

  const call = calls.filter((c) => c.cmd === "study_cards").at(-1);
  assert.equal(call.args.bookmarkedOnly, true, "the backend does the filtering");
  assert.equal(els["card-number"].textContent, "#2", "first bookmark in file order");
  assert.equal(els.progress.textContent, "1 / 2", "two bookmarks in the view");
  assert.equal(els["bookmark-view"].classList.contains("is-active"), true);
  assert.equal(els["bookmark-view-label"].textContent, "All cards (4)");

  els.next.click();
  assert.equal(els["card-number"].textContent, "#1", "the section 5 problem's first card");
  assert.match(els["question-body"].innerHTML, /front 1/);
  assert.equal(els.next.disabled, true, "the view ends at the last bookmark");
});

test("un-bookmarking inside the view removes the card and moves on", async () => {
  const { els, settle } = await openDeckWith(twoBookmarked());
  els["bookmark-view"].click();
  await settle();
  assert.equal(els.progress.textContent, "1 / 2");

  els.bookmark.click(); // un-bookmark card 2 while looking at it
  await settle();

  assert.equal(els.progress.textContent, "1 / 1", "the card left the view");
  assert.match(els["question-body"].innerHTML, /front 1/, "the neighbour takes its place");
  assert.equal(els["bookmark-label"].textContent, "Bookmarked");
});

test("emptying the view falls back to the whole deck", async () => {
  const cards = [card(1, 1, 4, "Problem A", { bookmark: true })];
  const { els, settle } = await openDeckWith(cards);

  els["bookmark-view"].click();
  await settle();
  assert.equal(els.progress.textContent, "1 / 1");

  els.bookmark.click(); // last bookmark gone
  await settle();

  assert.equal(els["bookmark-view"].classList.contains("is-active"), false, "back to the deck");
  assert.equal(els["bookmark-view"].disabled, true, "nothing left to view");
  assert.equal(els.progress.textContent, "1 / 1");
  assert.match(els["question-body"].innerHTML, /front 1/);
});

test("leaving the view returns to the same card in the full deck", async () => {
  const { els, settle } = await openDeckWith(twoBookmarked());

  els.next.click(); // card 2 (bookmarked) in the full deck
  els.next.click(); // card 3 (bookmarked)
  assert.equal(els.progress.textContent, "3 / 4");

  els["bookmark-view"].click();
  await settle();
  assert.equal(els.progress.textContent, "1 / 2", "the view always starts at its first card");

  els["bookmark-view"].click(); // toggle back
  await settle();
  assert.equal(els["bookmark-view"].classList.contains("is-active"), false);
  assert.equal(els.progress.textContent, "3 / 4", "the reader's card is restored");
  assert.match(els["question-body"].innerHTML, /front 1/);
});

test("opening a deck resets the bookmarks view", async () => {
  const { els, settle } = await openDeckWith(twoBookmarked());
  els["bookmark-view"].click();
  await settle();
  assert.equal(els["bookmark-view"].classList.contains("is-active"), true);

  els.back.click();
  await settle();
  els["deck-list"].children[0].children[0].click();
  await settle();

  assert.equal(els["bookmark-view"].classList.contains("is-active"), false);
  assert.equal(els.progress.textContent, "1 / 4", "the whole deck is back");
});
