//! Phase 2 / Phase 6 behaviour: importing into SQLite and preserving review history.

use std::path::Path;

use knowledge_recaller::db::{self, ImportOutcome};
use knowledge_recaller::parser;

fn sample() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../samples/ram-8086.md"))
        .expect("sample readable")
}

fn import(conn: &rusqlite::Connection, source: &str, path: &str) -> db::ImportReport {
    let parsed = parser::parse_with_deck_name(source, "ram-8086");
    db::import_deck(conn, Path::new(path), "ram-8086", &parsed.cards).expect("import ok")
}

#[test]
fn schema_is_created_and_import_inserts_every_card() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    // Two `#### Đề bài` sections, two questions each; numbers restart per section.
    assert_eq!(report.count(ImportOutcome::New), 4);
    assert_eq!(report.orphaned, 0);

    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    assert_eq!(cards.len(), 4);
    assert_eq!(
        cards.iter().map(|c| c.number).collect::<Vec<_>>(),
        vec![1, 2, 1, 2],
        "numbering restarts under each Đề bài"
    );
    assert_eq!(
        cards.iter().map(|c| c.section).collect::<Vec<_>>(),
        vec![4, 4, 5, 5],
        "section index keeps the two Đề bài blocks apart"
    );
    // Each card carries its own problem statement, and the two differ.
    assert!(!cards[0].problem.is_empty());
    assert_ne!(cards[0].problem, cards[2].problem);
    assert!(cards[0].problem.contains("32Kb"));
    assert!(cards[2].problem.contains("128KB"));
    // SVG round-trips through the DB separator encoding.
    assert!(cards[0].svg.is_empty());
    assert_eq!(cards[1].svg.len(), 1);
    assert!(cards[1].svg[0].contains("viewBox=\"0 0 1060 500\""));
    assert_eq!(cards[3].svg.len(), 1);
    // Heading context round-trips.
    assert_eq!(cards[0].context.len(), 4);
    assert_eq!(cards[0].context[3], "Đề bài");
    assert_eq!(cards[0].context[0], "Vi xử lý");
}

#[test]
fn reimport_of_unchanged_source_keeps_everything() {
    let conn = db::open_in_memory().unwrap();
    import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let again = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    assert_eq!(again.count(ImportOutcome::New), 0);
    assert_eq!(again.count(ImportOutcome::Kept), 4);
    assert_eq!(again.orphaned, 0);
    assert_eq!(db::cards_for_deck(&conn, again.deck_id).unwrap().len(), 4);
}

#[test]
fn renumbering_a_card_preserves_its_hash_and_state() {
    let conn = db::open_in_memory().unwrap();
    let first = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let hash_before = db::cards_for_deck(&conn, first.deck_id).unwrap()[1].hash.clone();

    // Renumber the first section's second Q/A pair only; both lines must change
    // together or the parser reports a mismatched answer.
    let edited = sample()
        .replacen("**Question #2: Hình vẽ**", "**Question #7: Hình vẽ**", 1)
        .replacen("**Answer #2: Hình vẽ**", "**Answer #7: Hình vẽ**", 1);
    let report = import(&conn, &edited, "/tmp/samples/ram-8086.md");
    assert_eq!(report.count(ImportOutcome::Kept), 4, "same content, same hashes");
    assert_eq!(report.orphaned, 0);

    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    assert_eq!(cards.len(), 4);
    assert_eq!(cards[1].hash, hash_before, "identity survives renumbering");
    assert_eq!(cards[1].number, 7);
}

#[test]
fn content_edit_creates_a_new_card_and_orphans_the_old_one() {
    let conn = db::open_in_memory().unwrap();
    let first = import(&conn, &sample(), "/tmp/samples/ram-8086.md");

    // Make srs_state for card 1 look reviewed, so we can see it survive as an orphan.
    let hash = db::cards_for_deck(&conn, first.deck_id).unwrap()[0].hash.clone();
    conn.execute(
        "INSERT INTO srs_state (deck_id, hash, reps) VALUES (?1, ?2, 5)",
        rusqlite::params![first.deck_id, hash],
    )
    .unwrap();

    let edited = sample().replace(
        "Khi đó vùng địa chỉ chẵn (low)",
        "Khi đó vùng địa chỉ CHẴN (low)",
    );
    let report = import(&conn, &edited, "/tmp/samples/ram-8086.md");
    assert_eq!(report.count(ImportOutcome::New), 1);
    assert_eq!(report.count(ImportOutcome::Kept), 3);
    assert_eq!(report.orphaned, 1);

    // Only the surviving cards are listed for study.
    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    assert_eq!(cards.len(), 4);
    assert!(!cards.iter().any(|c| c.hash == hash), "edited card is gone");

    // History of the old content is retained, not deleted.
    let reps: i64 = conn
        .query_row(
            "SELECT reps FROM srs_state WHERE deck_id = ?1 AND hash = ?2",
            rusqlite::params![first.deck_id, hash],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(reps, 5);
}

#[test]
fn reopening_a_file_db_sees_the_previous_import() {
    let dir = std::env::temp_dir().join(format!("kr-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("knowledge_recaller.db");
    let _ = std::fs::remove_file(&path);

    {
        let conn = db::open(&path).unwrap();
        let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
        assert_eq!(report.count(ImportOutcome::New), 4);
    }
    {
        let conn = db::open(&path).unwrap();
        let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
        assert_eq!(report.count(ImportOutcome::Kept), 4);
    }

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// Problem statements and deletion
// ---------------------------------------------------------------------------

#[test]
fn a_problem_statement_and_its_figures_survive_a_round_trip() {
    let sample = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../samples/DTTT1 mô hình nhỏ.md"
    ))
    .unwrap();
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample, "/tmp/samples/DTTT1.md");
    assert_eq!(report.cards.len(), 12);

    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    assert_eq!(cards[0].problem_svg.len(), 1, "the schematic is stored with the problem");
    assert!(cards[0].problem.contains("<!--svg:0-->"));
    assert!(!cards[0].problem.contains("<svg"));
    // Every card of a section shares the statement; the next section differs.
    assert_eq!(cards[0].problem, cards[3].problem);
    assert_ne!(cards[0].problem, cards[4].problem);
    assert_eq!(cards[0].section, cards[3].section);
    assert_ne!(cards[0].section, cards[4].section);

    // The study path exposes the same data.
    let study = db::cards_for_study(&conn, report.deck_id).unwrap();
    assert_eq!(study[0].problem_svg.len(), 1);
    assert!(study[0].problem.contains("$R_{in}$"));
}

#[test]
fn deleting_a_deck_removes_its_cards_and_history_only() {
    let conn = db::open_in_memory().unwrap();
    let keep = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let other = format!("{}{}", sample(), sample());
    let gone = import(&conn, &other, "/tmp/samples/other.md");
    assert_eq!(db::decks(&conn).unwrap().len(), 2);

    // Give the doomed deck some review history.
    let hash = db::cards_for_deck(&conn, gone.deck_id).unwrap()[0].hash.clone();
    conn.execute(
        "INSERT INTO srs_state (deck_id, hash, reps) VALUES (?1, ?2, 3)",
        rusqlite::params![gone.deck_id, hash],
    )
    .unwrap();

    assert!(db::delete_deck(&conn, gone.deck_id).unwrap());

    let decks = db::decks(&conn).unwrap();
    assert_eq!(decks.len(), 1, "only the kept deck remains");
    assert_eq!(decks[0].id, keep.deck_id);
    assert_eq!(db::cards_for_deck(&conn, keep.deck_id).unwrap().len(), 4);

    let left: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM cards WHERE deck_id = ?1",
            rusqlite::params![gone.deck_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0, "cards go with the deck");
    let history: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM srs_state WHERE deck_id = ?1",
            rusqlite::params![gone.deck_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(history, 0, "review history goes with the deck");
}

#[test]
fn deleting_an_unknown_deck_reports_no_removal() {
    let conn = db::open_in_memory().unwrap();
    assert!(!db::delete_deck(&conn, 999).unwrap());
}

#[test]
fn forgetting_history_keeps_the_cards() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let hash = db::cards_for_deck(&conn, report.deck_id).unwrap()[0].hash.clone();
    conn.execute(
        "INSERT INTO srs_state (deck_id, hash, reps) VALUES (?1, ?2, 4)",
        rusqlite::params![report.deck_id, hash],
    )
    .unwrap();

    assert_eq!(db::forget_history(&conn, report.deck_id).unwrap(), 1);
    assert_eq!(db::cards_for_deck(&conn, report.deck_id).unwrap().len(), 4);
    let history: i64 = conn
        .query_row("SELECT COUNT(*) FROM srs_state", [], |row| row.get(0))
        .unwrap();
    assert_eq!(history, 0);
}

// ---------------------------------------------------------------------------
// Bookmarks (favourites)
// ---------------------------------------------------------------------------

#[test]
fn bookmarking_toggles_and_is_reported_on_the_card() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    let id = cards[1].id;
    assert!(!cards[1].bookmark, "cards start unbookmarked");

    assert!(db::set_bookmark(&conn, id, true).unwrap());
    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    assert!(cards[1].bookmark, "the bookmark shows on the card");
    assert!(!cards[0].bookmark, "and only on that card");

    // Bookmarking twice is idempotent, not a duplicate-key error.
    assert!(db::set_bookmark(&conn, id, true).unwrap());
    assert_eq!(db::bookmark_count(&conn, report.deck_id).unwrap(), 1);

    assert!(!db::set_bookmark(&conn, id, false).unwrap());
    assert_eq!(db::bookmark_count(&conn, report.deck_id).unwrap(), 0);
}

#[test]
fn bookmarked_cards_come_back_in_file_order() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();

    // Bookmark out of order: the last card first, then the second.
    db::set_bookmark(&conn, cards[3].id, true).unwrap();
    db::set_bookmark(&conn, cards[1].id, true).unwrap();

    let marked = db::bookmarked_cards(&conn, report.deck_id).unwrap();
    assert_eq!(
        marked.iter().map(|c| c.id).collect::<Vec<_>>(),
        vec![cards[1].id, cards[3].id],
        "sequential order, not bookmarking order"
    );
    assert_eq!(marked[0].number, 2);
    assert_eq!(marked[1].number, 2, "the two Đề bài sections repeat #2");
    assert!(marked.iter().all(|c| c.bookmark));
}

#[test]
fn bookmarks_survive_reimport_and_are_scoped_to_their_deck() {
    let conn = db::open_in_memory().unwrap();
    let first = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let second = import(&conn, &sample(), "/tmp/samples/copy.md");
    let cards = db::cards_for_deck(&conn, first.deck_id).unwrap();
    db::set_bookmark(&conn, cards[0].id, true).unwrap();

    // Re-import unchanged content: the card keeps its id, so the bookmark stays.
    let again = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    assert_eq!(again.deck_id, first.deck_id);
    let cards = db::cards_for_deck(&conn, first.deck_id).unwrap();
    assert!(cards[0].bookmark, "bookmark survives a re-import");

    // The other deck has identical content, but its own cards and no bookmarks.
    assert_eq!(db::bookmark_count(&conn, second.deck_id).unwrap(), 0);
    assert!(db::bookmarked_cards(&conn, second.deck_id).unwrap().is_empty());
}

#[test]
fn deleting_a_deck_removes_its_bookmarks() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    db::set_bookmark(&conn, cards[0].id, true).unwrap();

    assert!(db::delete_deck(&conn, report.deck_id).unwrap());
    let left: i64 = conn
        .query_row("SELECT COUNT(*) FROM bookmarks", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 0, "bookmarks go with their cards");
}

#[test]
fn bookmarking_an_unknown_card_is_an_error() {
    let conn = db::open_in_memory().unwrap();
    assert!(db::set_bookmark(&conn, 424242, true).is_err());
    // Clearing a bookmark that was never set is a no-op, not an error.
    assert!(!db::set_bookmark(&conn, 424242, false).unwrap());
}

#[test]
fn an_orphaned_card_drops_out_of_the_bookmark_view() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let cards = db::cards_for_deck(&conn, report.deck_id).unwrap();
    db::set_bookmark(&conn, cards[1].id, true).unwrap();

    // Edit that one card's body so a re-import orphans it.
    let edited = sample().replace(
        "Vẽ sơ đồ ghép nối 2 IC RAM 16KB với 8086",
        "Vẽ sơ đồ ghép nối 2 IC RAM 16KB với 8086 (đã sửa)",
    );
    let again = import(&conn, &edited, "/tmp/samples/ram-8086.md");
    assert_eq!(again.orphaned, 1);

    assert!(
        db::bookmarked_cards(&conn, report.deck_id).unwrap().is_empty(),
        "an orphaned card must not appear in the bookmark view"
    );
    assert_eq!(db::bookmark_count(&conn, report.deck_id).unwrap(), 0);
}

// ---------------------------------------------------------------------------
// Subjects and deck lookup
// ---------------------------------------------------------------------------

#[test]
fn subjects_deduplicate_case_insensitively_and_reject_empty_names() {
    let conn = db::open_in_memory().unwrap();
    let s1 = db::create_subject(&conn, "  Electronics  ").unwrap();
    let s2 = db::create_subject(&conn, "electronics").unwrap();
    assert_eq!(s1.id, s2.id);
    assert_eq!(s2.name, "Electronics");
    assert_eq!(db::subjects(&conn).unwrap().len(), 1);
    assert!(db::create_subject(&conn, "   ").is_err());
}

#[test]
fn assigning_and_clearing_a_deck_subject_survives_reimport() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let math = db::create_subject(&conn, "Microprocessors").unwrap();
    let ee = db::create_subject(&conn, "Computer Architecture").unwrap();

    assert!(db::set_deck_subject(&conn, report.deck_id, Some(math.id)).unwrap());
    let deck = db::deck_by_id(&conn, report.deck_id).unwrap().unwrap();
    assert_eq!(deck.subject_id, Some(math.id));
    assert_eq!(deck.subject_name.as_deref(), Some("Microprocessors"));

    // Re-importing the same file updates metadata/cards without dropping the subject.
    import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let after_reimport = db::deck_by_id(&conn, report.deck_id).unwrap().unwrap();
    assert_eq!(after_reimport.subject_id, Some(math.id));

    // Reassign to another subject.
    assert!(db::set_deck_subject(&conn, report.deck_id, Some(ee.id)).unwrap());
    assert_eq!(
        db::decks(&conn).unwrap()[0].subject_name.as_deref(),
        Some("Computer Architecture")
    );

    // Clear subject back to unsorted.
    assert!(db::set_deck_subject(&conn, report.deck_id, None).unwrap());
    let cleared = db::deck_by_id(&conn, report.deck_id).unwrap().unwrap();
    assert_eq!(cleared.subject_id, None);
    assert_eq!(cleared.subject_name, None);

    // Unknown deck reports no update.
    assert!(!db::set_deck_subject(&conn, 99999, Some(ee.id)).unwrap());
}

#[test]
fn deleting_a_subject_clears_deck_assignment_without_deleting_the_deck() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/tmp/samples/ram-8086.md");
    let subject = db::create_subject(&conn, "Systems").unwrap();
    db::set_deck_subject(&conn, report.deck_id, Some(subject.id)).unwrap();

    conn.execute("DELETE FROM subjects WHERE id = ?1", [subject.id])
        .unwrap();

    let deck = db::deck_by_id(&conn, report.deck_id).unwrap().unwrap();
    assert_eq!(deck.subject_id, None);
    assert_eq!(deck.card_count, 4);
}

#[test]
fn migrating_a_legacy_db_adds_subjects_and_subject_id_column() {
    let dir = std::env::temp_dir().join(format!("kr-migrate-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("legacy.db");
    let _ = std::fs::remove_file(&path);

    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE decks (
                id INTEGER PRIMARY KEY,
                path TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL
            );
            INSERT INTO decks (path, name) VALUES ('/legacy/a.md', 'a');",
        )
        .unwrap();
    }

    let conn = db::open(&path).unwrap();
    let decks = db::decks(&conn).unwrap();
    assert_eq!(decks.len(), 1);
    assert_eq!(decks[0].subject_id, None);
    assert_eq!(decks[0].subject_name, None);

    let subj = db::create_subject(&conn, "Legacy").unwrap();
    assert!(db::set_deck_subject(&conn, decks[0].id, Some(subj.id)).unwrap());
    assert_eq!(db::decks(&conn).unwrap()[0].subject_name.as_deref(), Some("Legacy"));

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir_all(&dir);
}
