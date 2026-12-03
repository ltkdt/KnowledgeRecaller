//! Phase 4: deck listing and deck-scoped study, the queries behind the library UI.

use std::path::Path;

use knowledge_recaller::db::{self, ImportOutcome};
use knowledge_recaller::parser;

fn sample() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../samples/ram-8086.md"))
        .expect("sample readable")
}

fn import(conn: &rusqlite::Connection, source: &str, path: &str, name: &str) -> db::ImportReport {
    let parsed = parser::parse_with_deck_name(source, name);
    db::import_deck(conn, Path::new(path), name, &parsed.cards).expect("import ok")
}

#[test]
fn empty_database_lists_no_decks() {
    let conn = db::open_in_memory().unwrap();
    assert!(db::decks(&conn).unwrap().is_empty());
    assert!(db::all_cards(&conn).unwrap().is_empty());
}

#[test]
fn deck_list_reports_live_card_counts() {
    let conn = db::open_in_memory().unwrap();
    import(&conn, &sample(), "/kb/ram-8086.md", "ram-8086");

    let decks = db::decks(&conn).unwrap();
    assert_eq!(decks.len(), 1);
    assert_eq!(decks[0].name, "ram-8086");
    let imported = db::cards_for_deck(&conn, decks[0].id).unwrap().len();
    assert_eq!(decks[0].card_count, imported, "count matches the stored cards");
    assert!(imported >= 4, "the sample has two Đề bài sections: {imported}");
    assert!(decks[0].path.ends_with("ram-8086.md"));
}

#[test]
fn orphaned_cards_are_not_counted_in_the_deck_list() {
    let conn = db::open_in_memory().unwrap();
    import(&conn, &sample(), "/kb/ram-8086.md", "ram-8086");

    // Edit one answer so that card is replaced and the old row is orphaned.
    let edited = sample().replace(
        "Khi đó vùng địa chỉ chẵn (low)",
        "Khi đó vùng địa chỉ CHẴN (low)",
    );
    let report = import(&conn, &edited, "/kb/ram-8086.md", "ram-8086");
    assert_eq!(report.count(ImportOutcome::New), 1);
    assert_eq!(report.orphaned, 1);

    let decks = db::decks(&conn).unwrap();
    assert_eq!(
        decks[0].card_count,
        db::cards_for_deck(&conn, decks[0].id).unwrap().len(),
        "orphan excluded from the count"
    );
}

#[test]
fn study_is_scoped_to_one_deck() {
    let conn = db::open_in_memory().unwrap();
    let a = import(&conn, &sample(), "/kb/ram-8086.md", "ram-8086");

    // A second deck with a single hand-written card.
    let other = "> **Question #1: solo**\n>\n> front\n\n> **Answer #1: solo**\n>\n> back\n";
    import(&conn, other, "/kb/other.md", "other");

    let all = db::all_cards(&conn).unwrap();
    let only_a = db::cards_for_study(&conn, a.deck_id).unwrap();
    assert_eq!(all.len(), only_a.len() + 1, "every card plus the solo one");
    assert!(only_a.iter().all(|c| c.deck == "ram-8086"));

    let decks = db::decks(&conn).unwrap();
    let other_deck = decks.iter().find(|d| d.name == "other").unwrap();
    let only_other = db::cards_for_study(&conn, other_deck.id).unwrap();
    assert_eq!(only_other.len(), 1);
    assert_eq!(only_other[0].deck, "other");
}

#[test]
fn deck_scoped_study_preserves_svg_and_context() {
    let conn = db::open_in_memory().unwrap();
    let report = import(&conn, &sample(), "/kb/ram-8086.md", "ram-8086");

    let cards = db::cards_for_study(&conn, report.deck_id).unwrap();
    assert!(!cards.is_empty());
    // Figure cards keep their SVG through the deck-scoped query.
    let with_svg: Vec<_> = cards.iter().filter(|c| !c.svg.is_empty()).collect();
    assert_eq!(with_svg.len(), 2, "one figure per Đề bài section");
    assert!(with_svg[0].svg[0].contains("viewBox=\"0 0 1060 500\""));
    assert!(with_svg[1].svg[0].contains("viewBox=\"0 0 600 440\""));
    // Problem statements survive the deck-scoped query and differ per section.
    assert!(!cards[0].problem.is_empty());
    assert_ne!(cards[0].problem, cards[2].problem);
    assert_eq!(cards[0].context.len(), 4);
}
