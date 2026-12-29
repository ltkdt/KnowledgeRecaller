//! Tauri shell: window setup and the commands the WebView calls.
//!
//! The database lives behind a mutex in Tauri's managed state. Commands return
//! plain owned data (already-joined SVG lists and heading paths) so the WebView never
//! has to know about the separator encoding or SQLite details.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;
use serde::Serialize;
use tauri::Manager;

use crate::db;

#[derive(Serialize)]
pub struct AppInfo {
    name: String,
    version: String,
    /// Where the SQLite database lives (created on first import).
    db_path: String,
    /// Whether the database file exists yet.
    db_exists: bool,
}

#[derive(Serialize)]
pub struct DeckDto {
    id: i64,
    name: String,
    path: String,
    card_count: usize,
    subject_id: Option<i64>,
    subject_name: Option<String>,
    /// Whether the source Markdown file still exists at the imported path.
    file_exists: bool,
}

#[derive(Serialize)]
pub struct SubjectDto {
    id: i64,
    name: String,
}

fn source_file_exists(path: &str) -> bool {
    !path.is_empty() && std::path::Path::new(path).is_file()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardDto {
    id: i64,
    deck: String,
    number: u32,
    title: String,
    /// Markdown with `<!--svg:N-->` placeholders where figures sat.
    front: String,
    back: String,
    svg: Vec<String>,
    context: Vec<String>,
    /// Problem statement Markdown with `<!--svg:N-->` placeholders.
    problem: String,
    /// The problem statement's own figures, indexed by those placeholders.
    problem_svg: Vec<String>,
    section: u32,
    /// Bookmarked (favourite) state, toggled by the button under the card.
    bookmark: bool,
}

/// The open database, or `None` until a file exists to open.
struct Db(Mutex<Option<Connection>>);

fn lock(db: &Db) -> Result<MutexGuard<'_, Option<Connection>>, String> {
    db.0.lock().map_err(|_| "database lock poisoned".to_string())
}

/// Opens the database on first use, creating the schema if the file is new.
fn with_conn<T>(
    db: &Db,
    path: &std::path::Path,
    f: impl FnOnce(&Connection) -> rusqlite::Result<T>,
) -> Result<T, String> {
    let mut guard = lock(db)?;
    if guard.is_none() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
        }
        let conn = db::open(path).map_err(|err| format!("cannot open database: {err}"))?;
        *guard = Some(conn);
    }
    let conn = guard.as_ref().expect("connection was just set");
    f(conn).map_err(|err| format!("query failed: {err}"))
}

#[tauri::command]
fn app_info(app: tauri::AppHandle) -> AppInfo {
    let db_path = database_path(&app);
    AppInfo {
        name: "KnowledgeRecaller".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        db_exists: db_path.exists(),
        db_path: db_path.to_string_lossy().to_string(),
    }
}

#[tauri::command]
fn list_decks(app: tauri::AppHandle, db: tauri::State<'_, Db>) -> Result<Vec<DeckDto>, String> {
    let path = database_path(&app);
    let decks = with_conn(&db, &path, db::decks)?;
    Ok(decks
        .into_iter()
        .map(|d| DeckDto {
            file_exists: source_file_exists(&d.path),
            id: d.id,
            name: d.name,
            path: d.path,
            card_count: d.card_count,
            subject_id: d.subject_id,
            subject_name: d.subject_name,
        })
        .collect())
}

#[tauri::command]
fn list_subjects(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
) -> Result<Vec<SubjectDto>, String> {
    let path = database_path(&app);
    let subjects = with_conn(&db, &path, db::subjects)?;
    Ok(subjects
        .into_iter()
        .map(|s| SubjectDto {
            id: s.id,
            name: s.name,
        })
        .collect())
}

#[tauri::command]
fn create_subject(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    name: String,
) -> Result<SubjectDto, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Subject name cannot be empty.".to_string());
    }
    let path = database_path(&app);
    let subject = with_conn(&db, &path, |conn| db::create_subject(conn, trimmed))?;
    Ok(SubjectDto {
        id: subject.id,
        name: subject.name,
    })
}

#[tauri::command]
fn set_deck_subject(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    deck_id: i64,
    subject_id: Option<i64>,
) -> Result<bool, String> {
    let path = database_path(&app);
    with_conn(&db, &path, |conn| {
        db::set_deck_subject(conn, deck_id, subject_id)
    })
}

/// Removes a deck from the library, with its cards and review history.
/// Returns `true` when a deck was actually removed.
#[tauri::command]
fn delete_deck(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    deck_id: i64,
) -> Result<bool, String> {
    let path = database_path(&app);
    with_conn(&db, &path, |conn| db::delete_deck(conn, deck_id))
}

/// Clears a deck's review history but keeps its cards, so everything is due again.
#[tauri::command]
fn forget_history(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    deck_id: i64,
) -> Result<usize, String> {
    let path = database_path(&app);
    with_conn(&db, &path, |conn| db::forget_history(conn, deck_id))
}

/// Bookmarks or un-bookmarks one card. Returns the stored state.
#[tauri::command]
fn set_bookmark(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    card_id: i64,
    bookmarked: bool,
) -> Result<bool, String> {
    let path = database_path(&app);
    with_conn(&db, &path, |conn| {
        db::set_bookmark(conn, card_id, bookmarked)
    })
}

/// Live cards for study, scoped to one deck when `deck_id` is given.
///
/// With `bookmarked_only`, returns just that deck's bookmarked cards in the same file
/// order, which is what the "bookmarks" view steps through.
#[tauri::command]
fn study_cards(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    deck_id: Option<i64>,
    bookmarked_only: Option<bool>,
) -> Result<Vec<CardDto>, String> {
    let path = database_path(&app);
    let only_bookmarks = bookmarked_only.unwrap_or(false);
    let cards = with_conn(&db, &path, |conn| match deck_id {
        Some(id) if only_bookmarks => db::bookmarked_cards(conn, id),
        Some(id) => db::cards_for_study(conn, id),
        None => db::all_cards(conn),
    })?;
    Ok(cards.into_iter().map(CardDto::from).collect())
}

/// Result of importing one picked file, for the library screen.
#[derive(Serialize)]
pub struct ImportSummary {
    deck_id: i64,
    deck_name: String,
    card_count: usize,
    new: usize,
    updated: usize,
    kept: usize,
    orphaned: usize,
    warnings: usize,
}

fn import_markdown(
    db: &Db,
    db_path: &std::path::Path,
    path: &str,
    text: &str,
) -> Result<ImportSummary, String> {
    let deck_name = std::path::Path::new(path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "deck".to_string());

    let parsed = crate::parser::parse_with_deck_name(text, &deck_name);
    if parsed.cards.is_empty() {
        return Err(format!(
            "no cards found in {path} (expected `> **Question #n …**` / `> **Answer #n …**` blockquotes)"
        ));
    }

    let source = std::path::Path::new(path);
    let (report, warnings) = with_conn(db, db_path, |conn| {
        db::import_deck(conn, source, &deck_name, &parsed.cards)
    })
    .map(|report| (report, parsed.warnings.len()))?;

    let (new, updated, kept) = (
        report.count(db::ImportOutcome::New),
        report.count(db::ImportOutcome::Updated),
        report.count(db::ImportOutcome::Kept),
    );
    Ok(ImportSummary {
        deck_id: report.deck_id,
        deck_name: report.deck_name,
        card_count: parsed.cards.len(),
        new,
        updated,
        kept,
        orphaned: report.orphaned,
        warnings,
    })
}

/// Imports Markdown that the WebView already read (the fs plugin resolved the path).
/// Parsing and DB writes stay here so the CLI and the app share one code path.
#[tauri::command]
fn import_file(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    path: String,
    text: String,
) -> Result<ImportSummary, String> {
    let db_path = database_path(&app);
    import_markdown(&db, &db_path, &path, &text)
}

/// Re-reads an existing deck's Markdown file from its stored path and refreshes the
/// database via `import_deck`, preserving bookmarks, review history, and subject.
#[tauri::command]
fn update_deck(
    app: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    deck_id: i64,
) -> Result<ImportSummary, String> {
    let db_path = database_path(&app);
    let deck = with_conn(&db, &db_path, |conn| db::deck_by_id(conn, deck_id))?
        .ok_or_else(|| format!("deck {deck_id} not found"))?;
    if !source_file_exists(&deck.path) {
        return Err(format!(
            "Source file not found at original path: {}",
            deck.path
        ));
    }
    let text = std::fs::read_to_string(&deck.path)
        .map_err(|err| format!("cannot read {}: {err}", deck.path))?;
    import_markdown(&db, &db_path, &deck.path, &text)
}

impl From<db::StudyCard> for CardDto {
    fn from(card: db::StudyCard) -> Self {
        CardDto {
            id: card.id,
            deck: card.deck,
            number: card.number,
            title: card.title,
            front: card.front,
            back: card.back,
            svg: card.svg,
            context: card.context,
            problem: card.problem,
            problem_svg: card.problem_svg,
            section: card.section,
            bookmark: card.bookmark,
        }
    }
}

/// `<app data dir>/knowledge_recaller.db`.
fn database_path(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .map(|dir| dir.join("knowledge_recaller.db"))
        .unwrap_or_else(|_| PathBuf::from("knowledge_recaller.db"))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(Db(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            app_info,
            list_decks,
            list_subjects,
            create_subject,
            set_deck_subject,
            study_cards,
            import_file,
            update_deck,
            delete_deck,
            forget_history,
            set_bookmark
        ])
        .run(tauri::generate_context!())
        .expect("error while running KnowledgeRecaller");
}
