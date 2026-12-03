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
  return {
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
}

/** Loads main.js fresh with a stubbed Tauri API. */
async function loadApp({
  decks = [],
  cards = [],
  importSummary,
  failStudy = false,
  confirmAnswer = true,
} = {}) {
  const calls = [];
  const els = {};
  for (const m of html.matchAll(/<[a-z]+[^>]*id="([a-z-]+)"[^>]*>/g)) {
    els[m[1]] = makeEl(m[1]);
    els[m[1]].hidden = /\bhidden\b/.test(m[0]);
  }

  globalThis.document = {
    getElementById: (id) => els[id] ?? null,
    createElement: (tag) => makeEl(tag),
    addEventListener() {},
  };
  globalThis.__TAURI__ = {
    core: {
      invoke: async (cmd, args) => {
        calls.push({ cmd, args });
        if (cmd === "list_decks") return decks;
        if (cmd === "study_cards") {
          if (failStudy) throw new Error("boom");
          return cards;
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

  return { els, view, settle, calls };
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
// Library: deleting a deck
// ---------------------------------------------------------------------------

test("every deck row offers a delete button", async () => {
  const { els } = await loadApp({ decks: ONE_DECK });
  const row = els["deck-list"].children[0];
  assert.equal(row.children.length, 2, "deck button plus delete");
  assert.equal(row.children[1].className, "deck-delete");
  assert.equal(row.children[1].textContent, "Delete");
});

test("deleting a deck asks first and does nothing when dismissed", async () => {
  const { els, view, settle, calls } = await loadApp({
    decks: ONE_DECK,
    confirmAnswer: false,
  });
  els["deck-list"].children[0].children[1].click();
  await settle();
  assert.equal(calls.some((c) => c.cmd === "delete_deck"), false);
  assert.equal(view(), "library");
});

test("confirming the deletion removes the deck from the list", async () => {
  const { els, view, settle, calls } = await loadApp({ decks: [...ONE_DECK] });
  assert.equal(els["deck-list"].children.length, 1);

  els["deck-list"].children[0].children[1].click();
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
  els["deck-list"].children[0].children[1].click();
  await new Promise((r) => setTimeout(r, 60));
  assert.equal(view(), "library");
  assert.equal(els.card.hidden, true);
});
