//! `parser`: Markdown knowledge base → cards.
//!
//! Implements the grammar in `docs_EN/parser.md`: `#`–`######` headings build a
//! section context (never cards); a `**Question #n …**` blockquote followed by a
//! matching `**Answer #n …**` blockquote is one card. Card bodies are stored as
//! Markdown with the blockquote marker stripped, `<svg>` blocks are extracted
//! separately, and each card is hashed so re-import can keep review history.

use std::fmt;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// One card parsed from a `.md` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCard {
    /// `#n` label. Display only, never part of the identity hash.
    pub number: u32,
    pub title_front: String,
    pub title_back: String,
    /// Markdown, blockquote markers stripped, header line removed.
    pub front_md: String,
    pub back_md: String,
    /// `<svg>…</svg>` runs in document order, verbatim.
    pub svg: Vec<String>,
    /// Heading chain above the card, level 1 first.
    pub context: Vec<String>,
    /// Body of the innermost heading section (the `#### Đề bài` problem statement),
    /// Markdown with `<svg>` runs replaced by `<!--svg:N-->` placeholders.
    pub problem: String,
    /// The problem statement's own `<svg>…</svg>` runs, indexed by those placeholders.
    /// Kept apart from `svg` so a figure in the problem is never numbered against the
    /// card's figures.
    pub problem_svg: Vec<String>,
    /// 1-based index of that heading section within the deck, so two `#### Đề bài`
    /// sections that both start at `#1` stay distinguishable in the UI.
    pub section: u32,
    /// 1-based source line of the `Question` header.
    pub line: usize,
}

impl ParsedCard {
    /// Identity hash: normalized front + back Markdown. Excludes the `#n` label,
    /// titles, heading context, SVG and whitespace-only differences.
    pub fn hash(&self) -> String {
        let mut hasher = blake3::Hasher::new();
        hasher.update(normalize_md(&self.front_md).as_bytes());
        hasher.update(b"\0");
        hasher.update(normalize_md(&self.back_md).as_bytes());
        hasher.finalize().to_hex().to_string()
    }

    pub fn context_path(&self) -> String {
        self.context.join(" / ")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WarningKind {
    UnpairedQuestion,
    UnpairedAnswer,
    MismatchedAnswer { expected: u32, found: u32 },
    DuplicateNumber { first_line: usize },
    MalformedSvg,
    UnclosedMath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub line: usize,
    pub kind: WarningKind,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParseResult {
    pub deck_name: String,
    pub cards: Vec<ParsedCard>,
    pub warnings: Vec<Warning>,
}

impl ParseResult {
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }
}

#[derive(Debug)]
pub struct ParseError {
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parses a whole Markdown file into cards.
pub fn parse(source: &str) -> ParseResult {
    parse_with_deck_name(source, "")
}

pub fn parse_with_deck_name(source: &str, deck_name: &str) -> ParseResult {
    let mut result = ParseResult {
        deck_name: deck_name.to_string(),
        ..ParseResult::default()
    };
    // Open heading chain, index 0 = level 1.
    let mut headings: Vec<String> = Vec::new();
    let mut pending: Option<PendingQuestion> = None;
    // Body text belonging to the innermost open heading, and how many heading
    // sections have started so far (the innermost one's 1-based index).
    let mut section_body = String::new();
    let mut section_index: u32 = 0;
    let blocks = scan_blocks(source);

    for (i, block) in blocks.iter().enumerate() {
        match block {
            Block::Heading { line, level, text, end } => {
                warn_unpaired(&mut pending, &mut result);
                result.warnings.extend(unclosed_math_warnings(*line, &text));
                let level = *level;
                headings.truncate(level as usize - 1);
                headings.push(text.clone());
                section_index += 1;
                section_body = heading_body(source, *end, &blocks[i + 1..]);
            }
            Block::Quote(quote) => {
                result
                    .warnings
                    .extend(unclosed_math_warnings(quote.line, &quote.raw));
                match classify(&quote) {
                    Some(Header::Question { number, title }) => {
                        warn_unpaired(&mut pending, &mut result);
                        pending = Some(PendingQuestion {
                            number,
                            title,
                            line: quote.line,
                            body: quote.body.clone(),
                        });
                    }
                    Some(Header::Answer { number, title }) => match pending.take() {
                        Some(question) if question.number == number => {
                            let card = build_card(
                                question,
                                title.clone(),
                                quote.body.clone(),
                                headings.clone(),
                                section_body.clone(),
                                section_index,
                            );
                            push_card(card, &mut result);
                        }
                        Some(question) => {
                            result.warnings.push(Warning {
                                line: quote.line,
                                kind: WarningKind::MismatchedAnswer {
                                    expected: question.number,
                                    found: number,
                                },
                                message: format!(
                                    "Answer #{number} does not answer Question #{} (line {})",
                                    question.number, question.line
                                ),
                            });
                            // The stale question is dropped; keep scanning from the answer.
                        }
                        None => result.warnings.push(Warning {
                            line: quote.line,
                            kind: WarningKind::UnpairedAnswer,
                            message: format!("Answer #{number} has no preceding question"),
                        }),
                    },
                    None => {}
                }
            }
        }
    }
    warn_unpaired(&mut pending, &mut result);
    result
}

fn warn_unpaired(pending: &mut Option<PendingQuestion>, result: &mut ParseResult) {
    if let Some(question) = pending.take() {
        result.warnings.push(Warning {
            line: question.line,
            kind: WarningKind::UnpairedQuestion,
            message: format!(
                "Question #{} is not followed by a matching Answer",
                question.number
            ),
        });
    }
}

fn push_card(card: ParsedCard, result: &mut ParseResult) {
    // `#n` restarts under every `#### Đề bài` section by design, so a repeated number
    // is not a problem; identity comes from the content hash (Phase 7).
    if let Some(existing) = result.cards.iter().find(|c| c.hash() == card.hash()) {
        let first_line = existing.line;
        result.warnings.push(Warning {
            line: card.line,
            kind: WarningKind::DuplicateNumber {
                first_line,
            },
            message: format!("card content duplicates line {first_line}; keeping the first"),
        });
        return;
    }
    result.cards.push(card);
}

// ---------------------------------------------------------------------------
// Block scan
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum Block {
    Heading {
        line: usize,
        level: u8,
        text: String,
        /// Byte offset just past the heading line, used to locate its body.
        end: usize,
    },
    Quote(QuoteBlock),
}

#[derive(Debug)]
struct QuoteBlock {
    line: usize,
    /// Whole blockquote source, `>` markers stripped.
    raw: String,
    /// Everything after the header line.
    body: String,
}

#[derive(Debug)]
struct PendingQuestion {
    number: u32,
    title: String,
    line: usize,
    body: String,
}

/// Block scan built on pulldown-cmark's offset iterator: CommonMark decides what a
/// blockquote or heading is (so fences, nesting and blank-line handling are correct by
/// construction), and the source-range for each block is handed back as raw text.
fn scan_blocks(source: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    // `None` = not inside a blockquote; `Some(depth)` = inside `depth` nested quotes.
    let mut quote: Option<(usize, usize)> = None;
    let mut quote_depth = 0usize;

    for (event, range) in Parser::new_ext(source, cmark_options()).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => {
                quote_depth += 1;
                if quote_depth == 1 {
                    quote = Some((range.start, range.end));
                }
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                if quote_depth == 1 {
                    if let Some((start, _)) = quote.take() {
                        let raw = strip_quote_markers(&source[start..range.end]);
                        let body = strip_header_line(&raw);
                        blocks.push(Block::Quote(QuoteBlock {
                            line: line_of(source, start),
                            raw,
                            body,
                        }));
                    }
                }
                quote_depth = quote_depth.saturating_sub(1);
            }
            Event::Start(Tag::Heading { level, .. }) if quote_depth == 0 => {
                let line = line_of(source, range.start);
                let end = range.end;
                let text = heading_text(source, range, level);
                blocks.push(Block::Heading {
                    line,
                    level: level as u8,
                    text,
                    end,
                });
            }
            _ => {}
        }
    }
    blocks
}

/// Text belonging to a heading: the raw source from just after the heading line up to
/// the next heading or blockquote. This is the `#### Đề bài` problem statement.
fn heading_body(source: &str, heading_end: usize, rest: &[Block]) -> String {
    let stop = rest
        .iter()
        .find_map(|block| match block {
            Block::Heading { line, .. } => Some(*line),
            Block::Quote(quote) => Some(quote.line),
        })
        .map(|line| line_start(source, line))
        .unwrap_or(source.len());
    let body = &source[heading_end.min(source.len())..stop.min(source.len())];
    body.trim().to_string()
}

/// Byte offset where a 1-based line starts.
fn line_start(source: &str, line: usize) -> usize {
    source
        .match_indices('\n')
        .nth(line.saturating_sub(2))
        .map(|(i, _)| i + 1)
        .unwrap_or(source.len())
}

/// 1-based line number of a byte offset.
fn line_of(source: &str, offset: usize) -> usize {
    source[..offset.min(source.len())]
        .bytes()
        .filter(|b| *b == b'\n')
        .count()
        + 1
}

/// Text of a heading, with inline markup reduced to its literal characters.
fn heading_text(source: &str, range: std::ops::Range<usize>, level: HeadingLevel) -> String {
    let raw = &source[range.start..range.end];
    let hashes = level as usize;
    // Drop the leading `###…` run and any closing `###`, then flatten inline markup.
    let inner = raw.trim_start().trim_start_matches('#');
    let inner = inner.trim_start();
    let inner = inner.trim_end().trim_end_matches('#').trim_end();
    debug_assert!(hashes >= 1 && hashes <= 6);

    let mut text = String::new();
    for event in Parser::new_ext(inner, cmark_options()) {
        match event {
            Event::Text(t) | Event::Code(t) => text.push_str(&t),
            Event::SoftBreak | Event::HardBreak => text.push(' '),
            _ => {}
        }
    }
    text.trim().to_string()
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// Drops the leading header paragraph (the `**Question #n …**` / `**Answer #n …**`
/// line) and surrounding blank lines, leaving the card body Markdown.
fn strip_header_line(raw: &str) -> String {
    let mut lines: Vec<&str> = raw.lines().collect();
    while lines.first().map(|l| is_blank(l)).unwrap_or(false) {
        lines.remove(0);
    }
    if !lines.is_empty() {
        lines.remove(0);
    }
    while lines.first().map(|l| is_blank(l)).unwrap_or(false) {
        lines.remove(0);
    }
    while lines.last().map(|l| is_blank(l)).unwrap_or(false) {
        lines.pop();
    }
    lines.join("\n")
}

/// Strips one `>` marker per line from a raw blockquote slice, keeping inner nesting.
fn strip_quote_markers(raw: &str) -> String {
    raw.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let rest = trimmed.strip_prefix('>').unwrap_or(trimmed);
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            rest.trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Header classification
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum Header {
    Question { number: u32, title: String },
    Answer { number: u32, title: String },
}

/// Classifies a blockquote by its first non-blank line.
fn classify(quote: &QuoteBlock) -> Option<Header> {
    let first = quote.raw.lines().find(|l| !is_blank(l))?;
    let inner = first.trim();
    let inner = inner
        .strip_prefix("**")
        .and_then(|s| s.strip_suffix("**"))
        .or_else(|| inner.strip_prefix("__").and_then(|s| s.strip_suffix("__")))?;

    for (keyword, is_question) in [("Question", true), ("Answer", false)] {
        let Some(rest) = inner.strip_prefix(keyword) else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix('#') else {
            continue;
        };
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            continue;
        }
        let Ok(number) = digits.parse::<u32>() else {
            continue;
        };
        if number == 0 {
            continue;
        }
        let mut rest = &rest[digits.len()..];
        rest = rest.trim_end();
        rest = rest.trim_end_matches(['#', '.']).trim_end();
        let title = match rest.strip_prefix(':') {
            Some(t) => t.trim().to_string(),
            None if rest.is_empty() => String::new(),
            None => continue, // `Question #1 junk` is not a header
        };
        return Some(if is_question {
            Header::Question { number, title }
        } else {
            Header::Answer { number, title }
        });
    }
    None
}

// ---------------------------------------------------------------------------
// Card construction
// ---------------------------------------------------------------------------

fn build_card(
    question: PendingQuestion,
    title_back: String,
    back_body: String,
    context: Vec<String>,
    problem: String,
    section: u32,
) -> ParsedCard {
    let front = extract_svg(&question.body);
    let back = extract_svg(&back_body);
    let problem = extract_svg(&problem);
    let mut svg = front.svg;
    svg.extend(back.svg);
    ParsedCard {
        number: question.number,
        title_front: question.title,
        title_back,
        front_md: front.md,
        back_md: back.md,
        svg,
        context,
        problem: problem.md,
        problem_svg: problem.svg,
        section,
        line: question.line,
    }
}

struct Extracted {
    md: String,
    svg: Vec<String>,
}

/// Pulls `<svg>…</svg>` runs out of Markdown, leaving a placeholder comment so the
/// renderer can re-inject each figure at its original position.
fn extract_svg(md: &str) -> Extracted {
    let mut out = String::with_capacity(md.len());
    let mut svg = Vec::new();
    let mut rest = md;

    while let Some(start) = rest.find("<svg") {
        let before = &rest[..start];
        // Only treat it as a tag if the next char ends the tag name.
        let after_name = &rest[start + 4..];
        let is_tag = after_name
            .chars()
            .next()
            .map(|c| c.is_whitespace() || c == '>' || c == '/')
            .unwrap_or(false);
        if !is_tag {
            out.push_str(&before[..start]);
            out.push_str("<svg");
            rest = after_name;
            continue;
        }
        out.push_str(before);
        let Some(end_rel) = rest[start..].find("</svg>") else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let end = start + end_rel + "</svg>".len();
        let block = rest[start..end].to_string();
        // Well-formedness check: tags must balance.
        if is_balanced_svg(&block) {
            out.push_str(&format!("<!--svg:{}-->", svg.len()));
            svg.push(block);
        } else {
            out.push_str(&block);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);

    Extracted {
        md: out.trim().to_string(),
        svg,
    }
}

fn is_balanced_svg(block: &str) -> bool {
    let mut depth: i32 = 0;
    let mut rest = block;
    while let Some(pos) = rest.find('<') {
        let tail = &rest[pos..];
        if tail.starts_with("</svg") {
            depth -= 1;
            if depth < 0 {
                return false;
            }
        } else if tail.starts_with("<svg") {
            depth += 1;
        } else if tail.starts_with("<!--") {
            match tail.find("-->") {
                Some(end) => {
                    rest = &tail[end + 3..];
                    continue;
                }
                None => return false,
            }
        }
        match tail.find('>') {
            Some(end) => rest = &tail[end + 1..],
            None => return false,
        }
    }
    depth == 0
}

// ---------------------------------------------------------------------------
// Normalization and math checks
// ---------------------------------------------------------------------------

/// Whitespace normalization used for hashing: trims line ends, collapses runs of
/// 3+ newlines to 2, trims outer whitespace.
pub fn normalize_md(md: &str) -> String {
    let mut lines: Vec<String> = md.lines().map(|l| l.trim_end().to_string()).collect();
    while lines.first().map(|l| l.is_empty()).unwrap_or(false) {
        lines.remove(0);
    }
    while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    let mut out = String::new();
    let mut blank_run = 0;
    for line in lines {
        if line.is_empty() {
            blank_run += 1;
            if blank_run > 1 {
                continue;
            }
        } else {
            blank_run = 0;
        }
        out.push_str(&line);
        out.push('\n');
    }
    out.trim_end().to_string()
}

/// Flags `$` delimiters that never close, following the Obsidian rule that `$`
/// followed by a space is literal.
/// `text` with fenced code blocks and inline code spans blanked out, so a `$` sitting
/// inside a shell or make snippet never counts as a math delimiter. Mirrors what
/// `web/js/render.js` does before extracting math.
fn without_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fence: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let hashes = trimmed.chars().take_while(|c| *c == '`' || *c == '~').count();
        let is_fence = hashes >= 3;
        match fence {
            Some(len) => {
                // Inside a fence: drop the line, and close on a long-enough run.
                if is_fence && hashes >= len {
                    fence = None;
                }
                out.push('\n');
            }
            None if is_fence => {
                fence = Some(hashes);
                out.push('\n');
            }
            None => {
                // Blank out inline spans: `$HOME` in prose is code, not math.
                let mut line = line.to_string();
                while let Some(start) = line.find('`') {
                    let Some(rel_end) = line[start + 1..].find('`') else {
                        break;
                    };
                    let end = start + 1 + rel_end;
                    line.replace_range(start..=end, &" ".repeat(end - start + 1));
                }
                out.push_str(&line);
            }
        }
    }
    out
}

fn unclosed_math_warnings(line: usize, text: &str) -> Vec<Warning> {
    let mut warnings = Vec::new();
    let mut open = false;
    let scanned = without_code(text);
    let mut chars = scanned.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '$' {
            continue;
        }
        // `$$` is a display delimiter pair.
        if chars.peek() == Some(&'$') {
            chars.next();
            open = !open;
            continue;
        }
        // `$` followed by whitespace is literal, unless closing an open span.
        if !open && chars.peek().map(|c| c.is_whitespace()).unwrap_or(true) {
            continue;
        }
        open = !open;
    }
    if open {
        warnings.push(Warning {
            line,
            kind: WarningKind::UnclosedMath,
            message: "unclosed `$` math delimiter".to_string(),
        });
    }
    warnings
}

/// Options used for any CommonMark rendering done by the parser.
pub fn cmark_options() -> Options {
    Options::ENABLE_TABLES
}

// Keep the import list honest even if the scanner stops needing Parser directly.
#[allow(dead_code)]
fn _parser_marker(source: &str) -> usize {
    Parser::new_ext(source, cmark_options()).count()
}
