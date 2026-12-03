//! `import`: parse a Markdown knowledge base into the SQLite database.
//!
//! ```text
//! import <file.md> [--dry-run] [--db <path>] [--prune]
//! ```
//!
//! `--dry-run` parses and prints the cards without touching the database.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use knowledge_recaller::db;
use knowledge_recaller::parser;

struct Args {
    source: PathBuf,
    dry_run: bool,
    db_path: Option<PathBuf>,
    prune: bool,
}

fn usage() -> &'static str {
    "usage: import <file.md> [--dry-run] [--db <path>] [--prune]"
}

fn parse_args() -> Result<Args, String> {
    let mut source: Option<PathBuf> = None;
    let mut dry_run = false;
    let mut db_path: Option<PathBuf> = None;
    let mut prune = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dry-run" => dry_run = true,
            "--prune" => prune = true,
            "--db" => {
                let value = args.next().ok_or("--db needs a path")?;
                db_path = Some(PathBuf::from(value));
            }
            "-h" | "--help" => return Err(usage().to_string()),
            other if other.starts_with('-') => {
                return Err(format!("unknown flag {other}\n{}", usage()))
            }
            other => {
                if source.is_some() {
                    return Err(format!("only one source file is supported\n{}", usage()));
                }
                source = Some(PathBuf::from(other));
            }
        }
    }

    Ok(Args {
        source: source.ok_or_else(|| usage().to_string())?,
        dry_run,
        db_path,
        prune,
    })
}

fn default_db_path() -> PathBuf {
    if let Ok(dir) = std::env::var("KNOWLEDGE_RECALLER_DATA") {
        return PathBuf::from(dir).join("knowledge_recaller.db");
    }
    let base = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|_| {
            std::env::var("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".local").join("share"))
        })
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("knowledge-recaller").join("knowledge_recaller.db")
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    let source_text = match std::fs::read_to_string(&args.source) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("cannot read {}: {err}", args.source.display());
            return ExitCode::FAILURE;
        }
    };

    let deck_name = args
        .source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "deck".to_string());
    let result = parser::parse_with_deck_name(&source_text, &deck_name);

    for card in &result.cards {
        print_card(card);
    }
    for warning in &result.warnings {
        println!("warning: line {}: {}", warning.line, warning.message);
    }
    println!(
        "{} card(s), {} warning(s)",
        result.cards.len(),
        result.warnings.len()
    );

    if result.cards.is_empty() {
        eprintln!("no cards found in {}", args.source.display());
        return ExitCode::FAILURE;
    }

    if args.dry_run {
        println!("dry run: database untouched");
        return ExitCode::SUCCESS;
    }

    let db_path = args.db_path.unwrap_or_else(default_db_path);
    if let Some(parent) = db_path.parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                eprintln!("cannot create {}: {err}", parent.display());
                return ExitCode::FAILURE;
            }
        }
    }

    match import(&db_path, &args.source, &deck_name, &result, args.prune) {
        Ok(report) => {
            println!(
                "imported into {}: {} new, {} updated, {} kept, {} orphaned",
                db_path.display(),
                report.count(db::ImportOutcome::New),
                report.count(db::ImportOutcome::Updated),
                report.count(db::ImportOutcome::Kept),
                report.orphaned,
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("import failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn print_card(card: &parser::ParsedCard) {
    let front = card.front_md.lines().next().unwrap_or("");
    let preview: String = front.chars().take(60).collect();
    let math = count_math_spans(&card.front_md) + count_math_spans(&card.back_md);
    println!(
        "#{:<3} {} | {} (math: {}, svg: {})",
        card.number,
        card.context_path(),
        preview,
        math,
        card.svg.len()
    );
}

fn count_math_spans(md: &str) -> usize {
    let singles = md.replace("$$", "").matches('$').count();
    let display = md.matches("$$").count();
    singles / 2 + display / 2
}

fn import(
    db_path: &Path,
    source: &Path,
    deck_name: &str,
    result: &parser::ParseResult,
    prune: bool,
) -> Result<db::ImportReport, Box<dyn std::error::Error>> {
    let conn = db::open(db_path)?;
    let report = db::import_deck(&conn, source, deck_name, &result.cards)?;
    if prune {
        conn.execute(
            "DELETE FROM cards WHERE deck_id = ?1 AND orphaned = 1",
            [report.deck_id],
        )?;
    }
    Ok(report)
}
