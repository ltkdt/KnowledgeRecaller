//! SQLite persistence: decks, cards and FSRS review state.
//!
//! `cards` stores the card content and its identity `hash`; `srs_state` holds the
//! scheduling fields and is keyed by `(deck_id, hash)` so re-imports keep review
//! history even when the card row is rewritten.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use crate::parser::ParsedCard;

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS subjects (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);

CREATE TABLE IF NOT EXISTS decks (
    id         INTEGER PRIMARY KEY,
    path       TEXT NOT NULL UNIQUE,
    name       TEXT NOT NULL,
    subject_id INTEGER REFERENCES subjects(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS cards (
    id        INTEGER PRIMARY KEY,
    deck_id   INTEGER NOT NULL REFERENCES decks(id) ON DELETE CASCADE,
    hash      TEXT NOT NULL,
    number    INTEGER NOT NULL,
    title     TEXT NOT NULL,
    front     TEXT NOT NULL,
    back      TEXT NOT NULL,
    svg       TEXT NOT NULL,
    context   TEXT NOT NULL,
    problem   TEXT NOT NULL DEFAULT '',
    problem_svg TEXT NOT NULL DEFAULT '',
    section   INTEGER NOT NULL DEFAULT 0,
    orphaned  INTEGER NOT NULL DEFAULT 0,
    UNIQUE (deck_id, hash)
);

CREATE TABLE IF NOT EXISTS srs_state (
    deck_id    INTEGER NOT NULL REFERENCES decks(id) ON DELETE CASCADE,
    hash       TEXT NOT NULL,
    due        TEXT,
    stability  REAL NOT NULL DEFAULT 0,
    difficulty REAL NOT NULL DEFAULT 0,
    reps       INTEGER NOT NULL DEFAULT 0,
    lapses     INTEGER NOT NULL DEFAULT 0,
    last_rating INTEGER,
    last_review TEXT,
    PRIMARY KEY (deck_id, hash)
);

CREATE INDEX IF NOT EXISTS cards_deck ON cards(deck_id, orphaned);

CREATE TABLE IF NOT EXISTS bookmarks (
    card_id    INTEGER PRIMARY KEY REFERENCES cards(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportOutcome {
    New,
    Kept,
    Updated,
}

impl ImportOutcome {
    pub fn label(self) -> &'static str {
        match self {
            ImportOutcome::New => "new",
            ImportOutcome::Kept => "kept",
            ImportOutcome::Updated => "updated",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub deck_id: i64,
    pub deck_name: String,
    /// `(hash, outcome)` in parse order.
    pub cards: Vec<(String, ImportOutcome)>,
    pub orphaned: usize,
}

impl ImportReport {
    pub fn count(&self, outcome: ImportOutcome) -> usize {
        self.cards.iter().filter(|(_, o)| *o == outcome).count()
    }
}

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.execute_batch(SCHEMA)?;
    migrate(&conn)?;
    Ok(conn)
}

/// Adds columns that older databases lack. `CREATE TABLE IF NOT EXISTS` does not
/// alter an existing table, so upgrades need an explicit step.
fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let existing: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(cards)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        rows.collect::<rusqlite::Result<_>>()?
    };
    if !existing.iter().any(|c| c == "problem") {
        conn.execute_batch("ALTER TABLE cards ADD COLUMN problem TEXT NOT NULL DEFAULT ''")?;
    }
    if !existing.iter().any(|c| c == "problem_svg") {
        conn.execute_batch("ALTER TABLE cards ADD COLUMN problem_svg TEXT NOT NULL DEFAULT ''")?;
    }
    if !existing.iter().any(|c| c == "section") {
        conn.execute_batch("ALTER TABLE cards ADD COLUMN section INTEGER NOT NULL DEFAULT 0")?;
    }
    // Bookmarks arrived after the first databases were created; `CREATE TABLE IF NOT
    // EXISTS` in SCHEMA already covers this, but keep the upgrade explicit and obvious.
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS bookmarks (
            card_id    INTEGER PRIMARY KEY REFERENCES cards(id) ON DELETE CASCADE,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )?;
    // Subjects group decks in the library. Older databases lack the table and column.
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS subjects (
            id   INTEGER PRIMARY KEY,
            name TEXT NOT NULL UNIQUE COLLATE NOCASE
        )",
    )?;
    let deck_cols: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(decks)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        rows.collect::<rusqlite::Result<_>>()?
    };
    if !deck_cols.iter().any(|c| c == "subject_id") {
        conn.execute_batch(
            "ALTER TABLE decks ADD COLUMN subject_id INTEGER REFERENCES subjects(id) ON DELETE SET NULL",
        )?;
    }
    Ok(())
}

pub fn open_in_memory() -> rusqlite::Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.execute_batch(SCHEMA)?;
    migrate(&conn)?;
    Ok(conn)
}

/// Upserts the deck and its cards. Content changes overwrite the card row, while
/// `srs_state` is untouched, so history survives edits and re-imports.
pub fn import_deck(
    conn: &Connection,
    source_path: &Path,
    deck_name: &str,
    cards: &[ParsedCard],
) -> rusqlite::Result<ImportReport> {
    let path_text = normalize_path(source_path);
    conn.execute(
        "INSERT INTO decks (path, name) VALUES (?1, ?2)
         ON CONFLICT(path) DO UPDATE SET name = excluded.name",
        params![path_text, deck_name],
    )?;
    let deck_id: i64 = conn.query_row(
        "SELECT id FROM decks WHERE path = ?1",
        params![path_text],
        |row| row.get(0),
    )?;

    let tx = conn.unchecked_transaction()?;
    let mut outcomes = Vec::with_capacity(cards.len());

    for card in cards {
        let hash = card.hash();
        let svg = serde_svg(&card.svg);
        let context = card.context.join("\u{1f}");
        let problem = card.problem.clone();
        let problem_svg = serde_svg(&card.problem_svg);
        let section = card.section;
        let title = if card.title_front.is_empty() {
            card.title_back.clone()
        } else {
            card.title_front.clone()
        };

        let existing: Option<(i64, String, String, String, String)> = tx
            .query_row(
                "SELECT id, front, back, svg, problem_svg FROM cards
                 WHERE deck_id = ?1 AND hash = ?2",
                params![deck_id, hash],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .optional()?;

        let outcome = match existing {
            // Unchanged content only needs the display metadata refreshed; the problem
            // text and its figures are metadata too, so they are compared separately.
            Some((id, ref front, ref back, ref svg_db, ref problem_svg_db))
                if *front == card.front_md
                    && *back == card.back_md
                    && *svg_db == svg
                    && *problem_svg_db == problem_svg =>
            {
                tx.execute(
                    "UPDATE cards SET number = ?1, title = ?2, context = ?3, problem = ?4,
                            section = ?5, orphaned = 0 WHERE id = ?6",
                    params![card.number, title, context, problem, section, id],
                )?;
                ImportOutcome::Kept
            }
            Some((id, _, _, _, _)) => {
                tx.execute(
                    "UPDATE cards SET number = ?1, title = ?2, front = ?3, back = ?4,
                            svg = ?5, context = ?6, problem = ?7, problem_svg = ?8,
                            section = ?9, orphaned = 0
                     WHERE id = ?10",
                    params![
                        card.number,
                        title,
                        card.front_md,
                        card.back_md,
                        svg,
                        context,
                        problem,
                        problem_svg,
                        section,
                        id
                    ],
                )?;
                ImportOutcome::Updated
            }
            None => {
                tx.execute(
                    "INSERT INTO cards (deck_id, hash, number, title, front, back, svg, context,
                                        problem, problem_svg, section)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        deck_id, hash, card.number, title, card.front_md, card.back_md, svg,
                        context, problem, problem_svg, section
                    ],
                )?;
                ImportOutcome::New
            }
        };
        outcomes.push((hash, outcome));
    }

    // Cards in the DB that this import no longer produced become orphans; their
    // srs_state rows are kept so a later re-add restores history.
    tx.execute(
        "UPDATE cards SET orphaned = 1 WHERE deck_id = ?1",
        params![deck_id],
    )?;
    for (hash, _) in &outcomes {
        tx.execute(
            "UPDATE cards SET orphaned = 0 WHERE deck_id = ?1 AND hash = ?2",
            params![deck_id, hash],
        )?;
    }
    let orphaned: i64 = tx.query_row(
        "SELECT COUNT(*) FROM cards WHERE deck_id = ?1 AND orphaned = 1",
        params![deck_id],
        |row| row.get(0),
    )?;

    tx.commit()?;

    Ok(ImportReport {
        deck_id,
        deck_name: deck_name.to_string(),
        cards: outcomes,
        orphaned: orphaned as usize,
    })
}

/// Relative inputs get an absolute path so the same file always maps to one deck.
fn normalize_path(path: &Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string()
}

/// SVG blocks are stored as one string joined by a unit separator.
fn serde_svg(svg: &[String]) -> String {
    svg.join("\u{1f}")
}

pub fn parse_svg(raw: &str) -> Vec<String> {
    if raw.is_empty() {
        Vec::new()
    } else {
        raw.split('\u{1f}').map(|s| s.to_string()).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CardRow {
    pub id: i64,
    pub hash: String,
    pub number: u32,
    pub title: String,
    pub front: String,
    pub back: String,
    pub svg: Vec<String>,
    pub context: Vec<String>,
    pub problem: String,
    pub problem_svg: Vec<String>,
    pub section: u32,
    /// Whether this card is bookmarked (favourite).
    pub bookmark: bool,
}

/// Cards of a deck that are still present in the source, in file order.
pub fn cards_for_deck(conn: &Connection, deck_id: i64) -> rusqlite::Result<Vec<CardRow>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.hash, c.number, c.title, c.front, c.back, c.svg, c.context,
                c.problem, c.problem_svg, c.section, b.card_id IS NOT NULL
         FROM cards c LEFT JOIN bookmarks b ON b.card_id = c.id
         WHERE c.deck_id = ?1 AND c.orphaned = 0 ORDER BY c.id",
    )?;
    let rows = stmt.query_map(params![deck_id], |row| {
        let svg: String = row.get(6)?;
        let context: String = row.get(7)?;
        let problem_svg: String = row.get(9)?;
        Ok(CardRow {
            id: row.get(0)?,
            hash: row.get(1)?,
            number: row.get(2)?,
            title: row.get(3)?,
            front: row.get(4)?,
            back: row.get(5)?,
            svg: parse_svg(&svg),
            context: context
                .split('\u{1f}')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect(),
            problem: row.get(8)?,
            problem_svg: parse_svg(&problem_svg),
            section: row.get::<_, i64>(10)? as u32,
            bookmark: row.get(11)?,
        })
    })?;
    rows.collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckRow {
    pub id: i64,
    pub name: String,
    pub path: String,
    /// Cards that are still present in the source file.
    pub card_count: usize,
    pub subject_id: Option<i64>,
    pub subject_name: Option<String>,
}

/// All decks with their live card counts and optional subject, sorted by name.
pub fn decks(conn: &Connection) -> rusqlite::Result<Vec<DeckRow>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.name, d.path, COUNT(c.id), d.subject_id, s.name
         FROM decks d
         LEFT JOIN cards c ON c.deck_id = d.id AND c.orphaned = 0
         LEFT JOIN subjects s ON s.id = d.subject_id
         GROUP BY d.id
         ORDER BY d.name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], deck_row)?;
    rows.collect()
}

/// One deck with its live card count and optional subject, if it exists.
pub fn deck_by_id(conn: &Connection, deck_id: i64) -> rusqlite::Result<Option<DeckRow>> {
    conn.query_row(
        "SELECT d.id, d.name, d.path, COUNT(c.id), d.subject_id, s.name
         FROM decks d
         LEFT JOIN cards c ON c.deck_id = d.id AND c.orphaned = 0
         LEFT JOIN subjects s ON s.id = d.subject_id
         WHERE d.id = ?1
         GROUP BY d.id",
        params![deck_id],
        deck_row,
    )
    .optional()
}

fn deck_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DeckRow> {
    Ok(DeckRow {
        id: row.get(0)?,
        name: row.get(1)?,
        path: row.get(2)?,
        card_count: row.get::<_, i64>(3)? as usize,
        subject_id: row.get(4)?,
        subject_name: row.get(5)?,
    })
}

// ---------------------------------------------------------------------------
// Subjects
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectRow {
    pub id: i64,
    pub name: String,
}

/// All subjects sorted alphabetically (case-insensitive).
pub fn subjects(conn: &Connection) -> rusqlite::Result<Vec<SubjectRow>> {
    let mut stmt = conn.prepare("SELECT id, name FROM subjects ORDER BY name COLLATE NOCASE")?;
    let rows = stmt.query_map([], |row| {
        Ok(SubjectRow {
            id: row.get(0)?,
            name: row.get(1)?,
        })
    })?;
    rows.collect()
}

/// Creates a subject (or returns the existing one when the name matches case-insensitively).
pub fn create_subject(conn: &Connection, name: &str) -> rusqlite::Result<SubjectRow> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(rusqlite::Error::InvalidParameterName(
            "subject name cannot be empty".to_string(),
        ));
    }
    conn.execute(
        "INSERT INTO subjects (name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
        params![trimmed],
    )?;
    conn.query_row(
        "SELECT id, name FROM subjects WHERE name = ?1 COLLATE NOCASE",
        params![trimmed],
        |row| {
            Ok(SubjectRow {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        },
    )
}

/// Assigns a deck to a subject, or removes it from its subject when `None`.
/// Returns `true` when the deck existed and was updated.
pub fn set_deck_subject(
    conn: &Connection,
    deck_id: i64,
    subject_id: Option<i64>,
) -> rusqlite::Result<bool> {
    let updated = conn.execute(
        "UPDATE decks SET subject_id = ?1 WHERE id = ?2",
        params![subject_id, deck_id],
    )?;
    Ok(updated > 0)
}

/// Every live card across all decks, ordered by deck then import order, for study.
pub fn all_cards(conn: &Connection) -> rusqlite::Result<Vec<StudyCard>> {
    let mut stmt = conn.prepare(&format!(
        "{STUDY_SELECT} WHERE c.orphaned = 0 ORDER BY d.name COLLATE NOCASE, c.id"
    ))?;
    let rows = stmt.query_map([], study_row)?;
    rows.collect()
}

/// Live cards of one deck in file order, for deck-scoped study.
pub fn cards_for_study(conn: &Connection, deck_id: i64) -> rusqlite::Result<Vec<StudyCard>> {
    let mut stmt = conn.prepare(&format!(
        "{STUDY_SELECT} WHERE c.orphaned = 0 AND c.deck_id = ?1 ORDER BY c.id"
    ))?;
    let rows = stmt.query_map(params![deck_id], study_row)?;
    rows.collect()
}

const STUDY_SELECT: &str = "SELECT c.id, d.name, c.number, c.title, c.front, c.back, c.svg, c.context,
         c.problem, c.problem_svg, c.section, b.card_id IS NOT NULL
         FROM cards c
         JOIN decks d ON d.id = c.deck_id
         LEFT JOIN bookmarks b ON b.card_id = c.id";

fn study_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<StudyCard> {
    let svg: String = row.get(6)?;
    let context: String = row.get(7)?;
    let problem_svg: String = row.get(9)?;
    Ok(StudyCard {
        id: row.get(0)?,
        deck: row.get(1)?,
        number: row.get(2)?,
        title: row.get(3)?,
        front: row.get(4)?,
        back: row.get(5)?,
        svg: parse_svg(&svg),
        context: context
            .split('\u{1f}')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect(),
        problem: row.get(8)?,
        problem_svg: parse_svg(&problem_svg),
        section: row.get::<_, i64>(10)? as u32,
        bookmark: row.get(11)?,
    })
}

/// A card as the study screen needs it: both sides plus the figure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudyCard {
    pub id: i64,
    pub deck: String,
    pub number: u32,
    pub title: String,
    pub front: String,
    pub back: String,
    pub svg: Vec<String>,
    pub context: Vec<String>,
    pub problem: String,
    pub problem_svg: Vec<String>,
    pub section: u32,
    /// Whether this card is bookmarked (favourite).
    pub bookmark: bool,
}

// ---------------------------------------------------------------------------
// Deletion
// ---------------------------------------------------------------------------

/// Removes a deck with its cards *and* its review history.
///
/// This is the hard delete the library offers: `srs_state` rows are deleted
/// explicitly rather than left to `ON DELETE CASCADE` so the intent is visible here
/// and does not depend on the foreign-key pragma being on. Re-importing the file
/// afterwards starts every card from scratch.
pub fn delete_deck(conn: &Connection, deck_id: i64) -> rusqlite::Result<bool> {
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM srs_state WHERE deck_id = ?1", params![deck_id])?;
    tx.execute("DELETE FROM cards WHERE deck_id = ?1", params![deck_id])?;
    let removed = tx.execute("DELETE FROM decks WHERE id = ?1", params![deck_id])?;
    tx.commit()?;
    Ok(removed > 0)
}

/// Drops the review history of a deck but keeps its cards, so every card becomes due
/// again while its content and identity hash stay the same.
pub fn forget_history(conn: &Connection, deck_id: i64) -> rusqlite::Result<usize> {
    let removed = conn.execute(
        "DELETE FROM srs_state WHERE deck_id = ?1",
        params![deck_id],
    )?;
    Ok(removed)
}

// ---------------------------------------------------------------------------
// Bookmarks (favourites)
// ---------------------------------------------------------------------------

/// Sets or clears the bookmark on one card. Returns the state actually stored, so the
/// caller can trust the UI over its own optimistic guess.
///
/// Bookmarking is per card, not per deck, and the row survives re-imports for as long
/// as the card does (unchanged content keeps its `cards.id`).
pub fn set_bookmark(conn: &Connection, card_id: i64, bookmarked: bool) -> rusqlite::Result<bool> {
    if bookmarked {
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM cards WHERE id = ?1)",
            params![card_id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        conn.execute(
            "INSERT INTO bookmarks (card_id) VALUES (?1) ON CONFLICT(card_id) DO NOTHING",
            params![card_id],
        )?;
    } else {
        conn.execute("DELETE FROM bookmarks WHERE card_id = ?1", params![card_id])?;
    }
    is_bookmarked(conn, card_id)
}

/// Whether one card is bookmarked. Unknown cards read as not bookmarked.
pub fn is_bookmarked(conn: &Connection, card_id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM bookmarks WHERE card_id = ?1)",
        params![card_id],
        |row| row.get(0),
    )
}

/// Bookmarked, still-live cards of a deck, in file order — the order the "bookmarks
/// only" view steps through.
pub fn bookmarked_cards(conn: &Connection, deck_id: i64) -> rusqlite::Result<Vec<StudyCard>> {
    let mut stmt = conn.prepare(&format!(
        "{STUDY_SELECT} WHERE c.orphaned = 0 AND c.deck_id = ?1 AND b.card_id IS NOT NULL
         ORDER BY c.id"
    ))?;
    let rows = stmt.query_map(params![deck_id], study_row)?;
    rows.collect()
}

/// How many live cards of a deck are bookmarked.
pub fn bookmark_count(conn: &Connection, deck_id: i64) -> rusqlite::Result<usize> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cards c JOIN bookmarks b ON b.card_id = c.id
         WHERE c.deck_id = ?1 AND c.orphaned = 0",
        params![deck_id],
        |row| row.get(0),
    )?;
    Ok(count as usize)
}
