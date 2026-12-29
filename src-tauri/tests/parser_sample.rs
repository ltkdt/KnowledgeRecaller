//! Acceptance tests for Phase 1 against the real fixture, per docs_EN/parser.md §6.

use knowledge_recaller::parser::{self, WarningKind};

fn sample() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../samples/ram-8086.md");
    std::fs::read_to_string(path).expect("samples/ram-8086.md readable")
}

const HEADING_CHAIN: [&str; 4] = [
    "Vi xử lý",
    "Chương ghép nối vi xử lý với bộ nhớ và ngoại vi",
    "Ghép nối RAM với 8086 cho biết địa chỉ bắt đầu, và giải mã dùng NAND gate",
    "Đề bài",
];

#[test]
fn sample_yields_four_cards_and_no_warnings() {
    let result = parser::parse(&sample());
    assert_eq!(result.cards.len(), 4, "two Đề bài sections, two questions each");
    assert!(
        result.warnings.is_empty(),
        "unexpected warnings: {:?}",
        result.warnings
    );
}

#[test]
fn numbering_restarts_under_each_problem_section() {
    let cards = parser::parse(&sample()).cards;
    assert_eq!(
        cards.iter().map(|c| c.number).collect::<Vec<_>>(),
        vec![1, 2, 1, 2],
        "the template restarts numbering, so repeated #n is not a warning"
    );
}

#[test]
fn each_problem_section_keeps_its_own_statement() {
    let cards = parser::parse(&sample()).cards;
    // Cards 1-2 belong to the RAM problem, 3-4 to the ROM decoder problem.
    assert!(cards[0].problem.contains("32Kb"));
    assert_eq!(cards[0].problem, cards[1].problem, "same section, same problem");
    assert!(cards[2].problem.contains("128KB"));
    assert_eq!(cards[2].problem, cards[3].problem);
    assert_ne!(cards[0].problem, cards[2].problem);
    // The statement is the heading body only: the questions are not part of it.
    assert!(!cards[0].problem.contains("Question #"));
}

#[test]
fn problem_sections_are_distinguished_by_index() {
    let cards = parser::parse(&sample()).cards;
    assert_eq!(cards[0].section, cards[1].section);
    assert_ne!(cards[0].section, cards[2].section);
}

#[test]
fn every_card_carries_the_full_heading_chain() {
    for card in parser::parse(&sample()).cards {
        assert_eq!(card.context, HEADING_CHAIN, "card #{} context", card.number);
    }
}

#[test]
fn card_one_keeps_math_and_two_inline_spans_on_front() {
    let cards = parser::parse(&sample()).cards;
    let card = &cards[0];
    assert_eq!(card.number, 1);
    assert_eq!(card.title_front, "Cách chia địa chỉ");
    assert_eq!(card.title_back, "Cách chia địa chỉ");
    // Front: one paragraph, no math in this particular question.
    assert!(!card.front_md.contains('\n'), "front must be a single paragraph");
    assert_eq!(count_single_dollars(&card.front_md), 0, "no math on this front");
    assert!(card.front_md.contains("chẵn/lẻ"));
    // Header line and blockquote markers are gone.
    assert!(!card.front_md.contains("Question #"));
    assert!(!card.front_md.starts_with('>'));
}

#[test]
fn card_one_back_keeps_display_math_table_and_symbols() {
    let cards = parser::parse(&sample()).cards;
    let back = &cards[0].back_md;
    assert!(back.contains("$$"), "display math preserved");
    assert!(back.contains(r"\begin{cases}"), "cases block preserved verbatim");
    assert!(!back.contains(r"\cdot"), "no macro rewriting");
    assert!(back.contains("times"), "LaTeX commands untouched");
    assert!(back.contains("C7FFEh"), "closing prose present");
    // GFM table survives with all four rows and twelve columns.
    let table_rows: Vec<&str> = back
        .lines()
        .filter(|l| l.trim_start().starts_with('|'))
        .collect();
    assert_eq!(table_rows.len(), 6, "header + separator + 4 data rows");
    for row in &table_rows {
        assert_eq!(row.matches('|').count(), 13, "12 columns: {row}");
    }
    assert!(card_svg_count(&cards[0]) == 0, "card 1 has no SVG");
}

#[test]
fn card_two_extracts_exactly_one_svg_and_empties_the_body() {
    let cards = parser::parse(&sample()).cards;
    let card = &cards[1];
    assert_eq!(card.number, 2);
    assert_eq!(card.svg.len(), 1);
    let svg = &card.svg[0];
    assert!(svg.starts_with("<svg"));
    assert!(svg.ends_with("</svg>"));
    assert!(svg.contains(r#"viewBox="0 0 1060 500""#));
    assert!(svg.contains("currentColor"));
    assert!(svg.contains("text-decoration=\"overline\""));
    assert!(svg.contains("<tspan"));
    // The figure is replaced by a positional placeholder, nothing else remains.
    assert!(card.back_md.contains("<!--svg:0-->"));
    assert!(!card.back_md.contains("<svg"));
    assert_eq!(
        card.back_md.trim(),
        "<!--svg:0-->",
        "body is only the placeholder"
    );
}

#[test]
fn reimport_of_unchanged_source_is_stable() {
    let a = parser::parse(&sample());
    let b = parser::parse(&sample());
    let hashes_a: Vec<String> = a.cards.iter().map(|c| c.hash()).collect();
    let hashes_b: Vec<String> = b.cards.iter().map(|c| c.hash()).collect();
    assert_eq!(hashes_a, hashes_b);
    assert_eq!(hashes_a.len(), 4);
    let unique: std::collections::HashSet<_> = hashes_a.iter().collect();
    assert_eq!(unique.len(), 4, "every card has a distinct identity");
}

#[test]
fn hash_ignores_number_titles_context_and_svg() {
    let source = format!(
        "# Deck\n\n{}\n\n{}\n",
        card_block(1, "First", "What is $x$?", "It is $x$."),
        card_block(2, "Second", "Q2 text", "A2 text"),
    );
    let base = parser::parse(&source);
    assert_eq!(base.cards.len(), 2);

    // Renumber, retitle, and move under a different heading.
    let moved = format!(
        "## Other\n\n{}\n\n{}\n",
        card_block(7, "Retitled", "What is $x$?", "It is $x$."),
        card_block(9, "Second", "Q2 text", "A2 text"),
    );
    let after = parser::parse(&moved);
    assert_eq!(after.cards.len(), 2);
    assert_eq!(base.cards[0].hash(), after.cards[0].hash());
    assert_eq!(base.cards[1].hash(), after.cards[1].hash());
    assert_ne!(after.cards[0].context, base.cards[0].context);
}

#[test]
fn hash_changes_when_card_content_changes() {
    let a = parser::parse(&card_block(1, "T", "front text", "back text"));
    let b = parser::parse(&card_block(1, "T", "front text", "back text edited"));
    assert_ne!(a.cards[0].hash(), b.cards[0].hash());
}

#[test]
fn hash_ignores_whitespace_only_differences() {
    let a = parser::parse(&card_block(1, "T", "front text", "back text"));
    // Trailing spaces, `>`-only blank lines, and extra blank lines around the sides.
    let padded = "> **Question #1: T**\n>\n>\n> front text   \n>\n>\n\n\n> **Answer #1: T**\n>\n>\n> back text\n>\n";
    let b = parser::parse(padded);
    assert_eq!(a.cards[0].hash(), b.cards[0].hash());
}

#[test]
fn unpaired_question_warns_and_emits_nothing() {
    let source = "> **Question #1: lonely**\n>\n> front\n";
    let result = parser::parse(source);
    assert!(result.cards.is_empty());
    assert_eq!(result.warnings.len(), 1);
    assert_eq!(result.warnings[0].kind, WarningKind::UnpairedQuestion);
}

#[test]
fn mismatched_answer_number_warns() {
    let source = format!(
        "> **Question #1: t**\n>\n> front\n\n> **Answer #2: t**\n>\n> back\n"
    );
    let result = parser::parse(&source);
    assert!(result.cards.is_empty(), "no half card emitted");
    let kinds: Vec<&WarningKind> = result.warnings.iter().map(|w| &w.kind).collect();
    assert!(kinds.iter().any(|k| matches!(
        k,
        WarningKind::MismatchedAnswer {
            expected: 1,
            found: 2
        }
    )));
}

#[test]
fn answer_without_question_warns() {
    let result = parser::parse("> **Answer #1: t**\n>\n> back\n");
    assert!(result.cards.is_empty());
    assert_eq!(result.warnings[0].kind, WarningKind::UnpairedAnswer);
}

#[test]
fn duplicate_numbers_are_kept_without_warning() {
    // `#n` restarts per `#### Đề bài`, so reuse inside one deck is normal.
    let source = format!(
        "{}\n\n{}\n",
        card_block(1, "a", "front a", "back a"),
        card_block(1, "b", "front b", "back b"),
    );
    let result = parser::parse(&source);
    assert_eq!(result.cards.len(), 2, "duplicates are not merged");
    assert!(
        result.warnings.is_empty(),
        "repeated numbers are not warnings: {:?}",
        result.warnings
    );
}

#[test]
fn headings_never_produce_cards() {
    let result = parser::parse("# A\n\n## B\n\n### C\n\ntext only\n");
    assert!(result.cards.is_empty());
    assert!(result.warnings.is_empty());
}

#[test]
fn heading_context_truncates_on_sibling_headings() {
    let source = format!(
        "# Top\n\n## A\n\n{}\n\n## B\n\n{}\n",
        card_block(1, "a", "fa", "ba"),
        card_block(2, "b", "fb", "bb"),
    );
    let result = parser::parse(&source);
    assert_eq!(result.cards[0].context, vec!["Top", "A"]);
    assert_eq!(result.cards[1].context, vec!["Top", "B"], "## A popped");
}

#[test]
fn header_shaped_text_inside_a_fence_is_not_a_card() {
    let source = "```\n> **Question #1: fake**\n>\n> nope\n\n> **Answer #1: fake**\n>\n> nope\n```\n";
    let result = parser::parse(source);
    assert!(result.cards.is_empty());
}

#[test]
fn unclosed_dollar_warns() {
    let source = card_block(1, "t", "math $A_0 and more", "ok");
    let result = parser::parse(&source);
    assert!(result
        .warnings
        .iter()
        .any(|w| w.kind == WarningKind::UnclosedMath));
}

#[test]
fn nested_blockquote_stays_in_the_card_body() {
    let source = "> **Question #1: t**\n>\n> outer\n>\n> > quoted inside\n\n> **Answer #1: t**\n>\n> back\n";
    let result = parser::parse(source);
    assert_eq!(result.cards.len(), 1);
    assert!(result.cards[0].front_md.contains("quoted inside"));
}

#[test]
fn multiline_display_math_is_verbatim() {
    let source = "> **Question #1: t**\n>\n> f\n\n> **Answer #1: t**\n>\n> $$\n> a = b\n> $$\n";
    let result = parser::parse(source);
    let back = &result.cards[0].back_md;
    assert!(back.contains("$$\na = b\n$$"), "got: {back:?}");
}

// --- helpers -------------------------------------------------------------

fn card_block(n: u32, title: &str, front: &str, back: &str) -> String {
    format!("> **Question #{n}: {title}**\n> \n> {front}\n\n> **Answer #{n}: {title}**\n> \n> {back}")
}

fn count_single_dollars(md: &str) -> usize {
    md.replace("$$", "").matches('$').count()
}

fn card_svg_count(card: &parser::ParsedCard) -> usize {
    card.svg.len()
}

// ---------------------------------------------------------------------------
// Problem statements as their own card (samples/DTTT1 mô hình nhỏ.md)
// ---------------------------------------------------------------------------

fn dttt1() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../samples/DTTT1 mô hình nhỏ.md"
    );
    std::fs::read_to_string(path).expect("samples/DTTT1 mô hình nhỏ.md readable")
}

#[test]
fn a_problem_statement_carries_its_own_figures_and_math() {
    let cards = parser::parse(&dttt1()).cards;
    assert_eq!(cards.len(), 12, "three problems, four questions each");

    let first = &cards[0];
    assert_eq!(first.problem_svg.len(), 1, "the CE schematic belongs to the problem");
    // The figure is replaced by a placeholder so the renderer can place it inline.
    assert!(first.problem.contains("<!--svg:0-->"));
    assert!(!first.problem.contains("<svg"), "raw markup must not reach the renderer");
    // Inline and display math survive untouched.
    assert!(first.problem.contains("$R_{in}$"));
    assert!(first.problem.contains("$$") || first.problem.contains("$g_m"));

    // The schematic is the problem's, not the card's: no Q/A pair embeds it.
    assert!(first.svg.is_empty(), "cards have no figures of their own here");
    assert!(first.problem_svg[0].contains("viewBox=\"0 0 680 280\""));
}

#[test]
fn each_problem_section_has_exactly_one_figure() {
    let cards = parser::parse(&dttt1()).cards;
    let sections: Vec<(u32, usize)> = [0usize, 4, 8]
        .iter()
        .map(|&i| (cards[i].section, cards[i].problem_svg.len()))
        .collect();
    assert_eq!(sections, vec![(4, 1), (5, 1), (6, 1)]);
    // All four cards of one section share that section's single statement.
    assert_eq!(cards[0].problem, cards[3].problem);
    assert_ne!(cards[0].problem, cards[4].problem);
}

#[test]
fn problem_figures_are_not_numbered_against_card_figures() {
    // ram-8086 has figures in the *answer* bodies and none in the problem, so the two
    // lists must stay independent: a problem placeholder can never resolve to an
    // answer figure.
    let cards = parser::parse(&sample()).cards;
    assert_eq!(cards[0].problem_svg.len(), 0, "no figure in the RAM problem text");
    assert_eq!(cards[1].problem_svg.len(), 0);
    // The answer figure of Question #2 lives in the card's own list.
    assert_eq!(cards[1].svg.len(), 1);
    assert!(cards[1].problem.contains("Question #1") == false);
}

// ---------------------------------------------------------------------------
// `$` inside code is not math (knowledge-store files are full of shell snippets)
// ---------------------------------------------------------------------------

#[test]
fn dollars_inside_code_do_not_warn_about_unclosed_math() {
    let source = "\
# S

## C

### T

#### Đề bài

Run it.

> **Question #1: q**
>
> ```sh
> echo $HOME and $USER
> ```
>
> Also `$PATH` inline.

> **Answer #1: q**
>
> ```make
> all:
> \t$(CC) -o app app.c
> ```

> **Question #2: q2**
>
> ```python
> print(f\"$x\")  # $HOME literal
> ```
>
> Real math still counts: $y = 1$.

> **Answer #2: q2**
>
> Done.
";
    let result = parser::parse(source);
    assert_eq!(result.cards.len(), 2);
    assert!(
        result.warnings.is_empty(),
        "code spans must not be scanned for math: {:?}",
        result.warnings
    );
}

#[test]
fn a_genuinely_unclosed_dollar_still_warns() {
    let source = "\
# S

## C

### T

#### Đề bài

P.

> **Question #1: q**
>
> A real unclosed span $x^2 here.

> **Answer #1: q**
>
> Fine.
";
    let result = parser::parse(source);
    assert_eq!(result.cards.len(), 1);
    assert_eq!(
        result
            .warnings
            .iter()
            .filter(|w| w.kind == WarningKind::UnclosedMath)
            .count(),
        1,
        "the check must still catch real mistakes: {:?}",
        result.warnings
    );
}

#[test]
fn a_problem_statement_figure_lands_in_the_problem_not_the_card() {
    let source = "\
# S

## C

### T

#### Đề bài

Read the schematic.

<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"><rect width=\"10\" height=\"10\"/></svg>

> **Question #1: q**
>
> Ask.

> **Answer #1: q**
>
> Answer.
";
    let cards = parser::parse(source).cards;
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].problem_svg.len(), 1);
    assert!(cards[0].problem.contains("<!--svg:0-->"));
    assert!(cards[0].svg.is_empty(), "the figure belongs to the problem");
}
