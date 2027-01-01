//! The Spanish norm rules: the five slips a deterministic check warns about, and the one-step fix
//! for each. No model and no network — the same text always gives the same slips.
//!
//! A slip is found in the block's source bytes and placed twice: on the source, so the fix is a
//! splice that keeps every byte outside it, and on the text the editor shows (UTF-16 code units),
//! so the underline and the editor's own fix land on the same stretch.
//!
//! The words of a heading, a list, a quote or a table are read where the editor shows them, one text
//! at a time, since the bytes around them are Markdown structure and not prose. A fix of those words
//! is made in the block as the editor would write it, and every byte of the block it does not change
//! is kept.

use std::ops::Range;

use crate::base::error::EditError;
use crate::base::lines::lines;
use crate::base::offsets::{TextOffsets, utf16_len};
use crate::text::blocks::fixed_is_prose;
use crate::text::document::{Block, BlockKind, Document, RichReplacement};
use crate::text::rich_text;

/// Which of the five norm slips a warning is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlipKind {
    /// A dialogue line opening with `-` or `--` instead of an em dash.
    Dash,
    /// A pair of straight double quotes instead of «».
    Quotes,
    /// A question or an exclamation that closes with `?` or `!` and never opens with `¿` or `¡`.
    Opening,
    /// Three dots instead of an ellipsis.
    Dots,
    /// Two or more spaces between two words.
    Space,
}

/// One replacement a fix makes: the source bytes it splices, the shown text it covers, and what
/// goes there instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// The bytes of the file the replacement takes the place of. Empty, at the start of the block,
    /// for a slip in the words of a heading, list, quote or table: those are fixed on the shown text.
    pub source: Range<usize>,
    /// The same stretch in the block's shown text, in UTF-16 code units.
    pub plain: Range<usize>,
    /// The text that goes there.
    pub replacement: String,
}

/// One norm slip: where it is marked and the replacements that fix it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slip {
    /// The block the slip is in.
    pub block_id: String,
    /// Which slip it is.
    pub kind: SlipKind,
    /// The stretch the underline covers, in the block's shown text, in UTF-16 code units.
    pub mark: Range<usize>,
    /// The replacements that fix it, in order.
    pub pieces: Vec<Piece>,
    /// Whether the slip is in the words of a heading, list, quote or table, which are read line by
    /// line and whose shown text is the lines joined by a line break.
    pub rich: bool,
}

/// Every norm slip of a branch, in the order the blocks and lines hold them. The front matter is
/// never checked; neither are list items, lines of only hyphens, or the spaces at a line's edges.
/// Markdown structure that is not prose — code, headings, quotes, tables, thematic breaks — is left
/// alone whole, so a fix never rewrites a byte of it.
#[must_use]
pub fn check(document: &Document) -> Vec<Slip> {
    let mut out = Vec::new();
    for block in document.blocks() {
        out.extend(block_slips(document, block));
    }
    out
}

fn block_slips(document: &Document, block: &Block) -> Vec<Slip> {
    let source = document.text_of(block);
    let prose = match block.kind.as_source() {
        BlockKind::Paragraph => true,
        BlockKind::Fixed { rule: true } => false,
        BlockKind::Fixed { rule: false } | BlockKind::Rich => fixed_is_prose(source),
    };
    if !prose {
        return if block.kind == BlockKind::Rich {
            rich_slips(document, block)
        } else {
            Vec::new()
        };
    }
    let map = PlainMap::of(document, block);
    let base = document.start_of(block);
    raw_slips(source)
        .into_iter()
        .map(|raw| raw.into_slip(block.id.clone(), &map, base))
        .collect()
}

/// The slips in the words of a heading, a list, a quote or a table: each text is read on its own, the
/// way a paragraph is, and a slip is placed on the block's shown text, its texts joined by a line break.
/// Inline code is not prose.
fn rich_slips(document: &Document, block: &Block) -> Vec<Slip> {
    let Some(node) = document.rich_of(block) else {
        return Vec::new();
    };
    let at = document.start_of(block);
    let mut out = Vec::new();
    let mut base = 0;
    for text in rich_text::texts(&node) {
        let shown = rich_text::shown(text);
        let code = code_runs(text);
        let map = TextOffsets::new(&shown);
        let place =
            |bytes: &Range<usize>| base + map.units_at(bytes.start)..base + map.units_at(bytes.end);
        for raw in raw_slips(&shown)
            .into_iter()
            .filter(|raw| outside_code(&code, raw.mark.start))
        {
            out.push(Slip {
                block_id: block.id.clone(),
                kind: raw.kind,
                mark: place(&raw.mark),
                pieces: raw
                    .pieces
                    .iter()
                    .map(|(range, replacement)| Piece {
                        source: at..at,
                        plain: place(range),
                        replacement: replacement.clone(),
                    })
                    .collect(),
                rich: true,
            });
        }
        base += utf16_len(&shown) as usize + 1;
    }
    out
}

/// Where the inline code of a text lies in its shown words, in bytes.
fn code_runs(text: &crate::text::rich::Text) -> Vec<Range<usize>> {
    let mut at = 0;
    let mut out = Vec::new();
    for run in &text.runs {
        if run.code {
            out.push(at..at + run.text.len());
        }
        at += run.text.len();
    }
    out
}

/// The document with the fixes of the slips in the words of headings, lists, quotes and tables made,
/// as the author's own edit in the editor would make them. Slips of any other block are left alone.
///
/// # Errors
/// When the document has not the words a slip is in.
pub fn fix_rich(document: &Document, slips: &[Slip]) -> Result<Document, EditError> {
    let mut replacements = Vec::new();
    for slip in slips.iter().filter(|slip| slip.rich) {
        let Some(block) = document
            .blocks()
            .iter()
            .find(|block| block.id == slip.block_id)
        else {
            continue;
        };
        let lines = document.rich_lines_of(block).unwrap_or_default();
        for piece in &slip.pieces {
            let mut base = 0;
            for (line, words) in lines.iter().enumerate() {
                let length = utf16_len(words) as usize;
                if piece.plain.start >= base && piece.plain.end <= base + length {
                    replacements.push(RichReplacement {
                        block_id: slip.block_id.clone(),
                        line,
                        start: piece.plain.start - base,
                        end: piece.plain.end - base,
                        with: piece.replacement.clone(),
                    });
                    break;
                }
                base += length + 1;
            }
        }
    }
    if replacements.is_empty() {
        return Ok(document.clone());
    }
    document.replace_in_rich(&replacements)
}

/// A slip as found in a block's own bytes, before it is placed on the file and on the shown text.
struct RawSlip {
    kind: SlipKind,
    mark: Range<usize>,
    pieces: Vec<(Range<usize>, String)>,
}

impl RawSlip {
    fn into_slip(self, block_id: String, map: &PlainMap, base: usize) -> Slip {
        let pieces = self
            .pieces
            .into_iter()
            .map(|(range, replacement)| Piece {
                source: base + range.start..base + range.end,
                plain: map.range(&range),
                replacement,
            })
            .collect();
        Slip {
            block_id,
            kind: self.kind,
            mark: map.range(&self.mark),
            pieces,
            rich: false,
        }
    }
}

fn raw_slips(source: &str) -> Vec<RawSlip> {
    let all = lines(source);
    let code = code_spans(source);
    // A question may run over a hard-wrapped line, so its opening mark is looked for in the whole
    // block; each slip is then listed with the line that closes it. A quotation may run over one too:
    // the straight quotes are paired across the lines of the block and each pair is listed with the
    // line it opens on.
    let mut openings = opening_slips(source, &code).into_iter().peekable();
    let mut quotations = quote_slips(source, &code).into_iter().peekable();
    let mut out = Vec::new();
    for (i, line) in all.iter().enumerate() {
        let text = &source[line.start..line.content_end];
        let prev = i
            .checked_sub(1)
            .map(|k| &source[all[k].start..all[k].content_end]);
        let next = all.get(i + 1).map(|l| &source[l.start..l.content_end]);
        out.extend(
            line_slips(text, line.start, prev, next)
                .into_iter()
                .filter(|slip| outside_code(&code, slip.mark.start)),
        );
        while let Some(slip) = quotations.next_if(|slip| slip.mark.start < line.content_end) {
            out.push(slip);
        }
        while let Some(slip) = openings.next_if(|slip| slip.mark.start < line.content_end) {
            out.push(slip);
        }
    }
    out.extend(quotations);
    out.extend(openings);
    out
}

fn line_slips(text: &str, offset: usize, prev: Option<&str>, next: Option<&str>) -> Vec<RawSlip> {
    let mut out = Vec::new();
    let dash = dialogue_dash(text, prev, next);
    let dash_end = dash.as_ref().map_or(0, |slip| slip.pieces[0].0.end);
    if let Some(slip) = dash {
        out.push(slip.offset(offset));
    }
    out.extend(dot_slips(text, offset));
    out.extend(space_slips(text, offset, dash_end));
    out
}

impl RawSlip {
    fn offset(mut self, by: usize) -> Self {
        self.mark.start += by;
        self.mark.end += by;
        for (range, _) in &mut self.pieces {
            range.start += by;
            range.end += by;
        }
        self
    }
}

// ── The four slips ──────────────────────────────────────────────────────────────────────────────

/// A dialogue line opening with `-` or `--`: the dashes and the spaces after them become one em
/// dash joined to the first word. A list item and a line of only hyphens are not dialogue.
fn dialogue_dash(text: &str, prev: Option<&str>, next: Option<&str>) -> Option<RawSlip> {
    let lead = text.len() - text.trim_start_matches([' ', '\t']).len();
    let rest = &text[lead..];
    if !rest.starts_with('-') || only_hyphens(rest) || list_item(rest, prev, next) {
        return None;
    }
    let dashes = rest.chars().take_while(|c| *c == '-').count();
    let after = &rest[dashes..];
    let spaces = after.len() - after.trim_start_matches([' ', '\t']).len();
    let end = lead + dashes + spaces;
    Some(RawSlip {
        kind: SlipKind::Dash,
        mark: lead..lead + dashes,
        pieces: vec![(lead..end, "—".to_owned())],
    })
}

fn only_hyphens(rest: &str) -> bool {
    rest.trim_end_matches([' ', '\t']).chars().all(|c| c == '-')
}

/// Whether a line opening with `- ` is a Markdown list item: the line right before or after it,
/// with no blank line between, also opens with `- `.
fn list_item(rest: &str, prev: Option<&str>, next: Option<&str>) -> bool {
    opens_list(rest) && (prev.is_some_and(opens_list) || next.is_some_and(opens_list))
}

fn opens_list(text: &str) -> bool {
    let mut chars = text.trim_start_matches([' ', '\t']).chars();
    chars.next() == Some('-') && chars.next().is_some_and(|c| matches!(c, ' ' | '\t'))
}

/// Three dots become an ellipsis. A longer run of dots is left alone.
fn dot_slips(text: &str, offset: usize) -> Vec<RawSlip> {
    let mut out = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c != '.' {
            continue;
        }
        let mut run = 1;
        while chars.peek().is_some_and(|(_, ch)| *ch == '.') {
            chars.next();
            run += 1;
        }
        if run == 3 {
            let range = offset + at..offset + at + run;
            out.push(RawSlip {
                kind: SlipKind::Dots,
                mark: range.clone(),
                pieces: vec![(range, "…".to_owned())],
            });
        }
    }
    out
}

/// Two or more spaces between two words become one. The spaces at a line's edges are not between
/// words, so they stay; neither are the spaces a dialogue dash's fix already takes, which end at
/// `dash_end` (0 when the line opens with no dialogue dash).
fn space_slips(text: &str, offset: usize, dash_end: usize) -> Vec<RawSlip> {
    let mut out = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c != ' ' {
            continue;
        }
        let mut run = 1;
        while chars.peek().is_some_and(|(_, ch)| *ch == ' ') {
            chars.next();
            run += 1;
        }
        let before = text[..at].chars().next_back();
        let after = text[at + run..].chars().next();
        if run >= 2
            && at >= dash_end
            && before.is_some_and(|c| !c.is_whitespace())
            && after.is_some_and(|c| !c.is_whitespace())
        {
            let range = offset + at..offset + at + run;
            out.push(RawSlip {
                kind: SlipKind::Space,
                mark: range.clone(),
                pieces: vec![(range, " ".to_owned())],
            });
        }
    }
    out
}

/// Each pair of straight double quotes becomes «»; an unpaired quote is left alone. The pairs are made
/// over the whole block, so a quotation that a hard-wrapped line splits is still one pair, and where each quote
/// stands says whether it opens or closes, so one that is missing never turns the pairs after it round. A
/// backslash-escaped quote is not a slip: the bytes `\"` in the source show a plain `"` character, not an opening
/// or closing one, and neither is a quote inside an inline code span.
fn quote_slips(source: &str, code: &[Range<usize>]) -> Vec<RawSlip> {
    let mut out = Vec::new();
    let mut opened: Option<usize> = None;
    let quotes = source
        .char_indices()
        .filter(|(at, c)| *c == '"' && !is_escaped(source, *at) && outside_code(code, *at));
    for (at, _) in quotes {
        opened = match (quote_side(source, at), opened) {
            (QuoteSide::Opens, _) | (QuoteSide::Either, None) => Some(at),
            (QuoteSide::Closes, None) => None,
            (QuoteSide::Closes | QuoteSide::Either, Some(open)) => {
                out.push(RawSlip {
                    kind: SlipKind::Quotes,
                    mark: open..at + 1,
                    pieces: vec![
                        (open..open + 1, "«".to_owned()),
                        (at..at + 1, "»".to_owned()),
                    ],
                });
                None
            }
        };
    }
    out
}

/// What a straight quote can be, from the characters beside it.
#[derive(Clone, Copy)]
enum QuoteSide {
    /// A word starts after it and none ends before it.
    Opens,
    /// Something ends right before it and no word starts after it.
    Closes,
    /// Its neighbours do not tell (`" hola "`).
    Either,
}

fn quote_side(source: &str, at: usize) -> QuoteSide {
    let before = source[..at].chars().next_back();
    let after = source[at + 1..].chars().next();
    let word_starts = after.is_some_and(|c| c.is_alphanumeric() || BEFORE_QUOTED.contains(&c));
    let nothing_ends = before.is_none_or(|c| c.is_whitespace() || BEFORE_WORD.contains(&c));
    if word_starts && nothing_ends {
        QuoteSide::Opens
    } else if !word_starts && before.is_some_and(|c| !c.is_whitespace()) {
        QuoteSide::Closes
    } else {
        QuoteSide::Either
    }
}

/// What may stand between an opening quote and its first word.
const BEFORE_QUOTED: &[char] = &['¿', '¡', '«', '“', '‘', '(', '[', '—', '…', '*', '_'];

/// The characters that may follow a closing `?` or `!`: what closes a quote, a bracket or an emphasis,
/// and the punctuation after them. A mark followed by a letter (a link's query, `¿Qué?no`) is not one.
const AFTER_CLOSING: &[char] = &[
    '»', '”', '"', '’', '\'', ')', ']', '*', '_', '.', ',', ';', ':', '…', '—',
];

/// What may stand between where a sentence starts and its first word: spaces, a dialogue dash, an
/// opening quote or bracket, an emphasis mark.
const BEFORE_WORD: &[char] = &['—', '–', '-', '«', '“', '"', '‘', '\'', '(', '[', '*', '_'];

/// Each question or exclamation whose opening mark is missing: a run of `?` or `!` that closes a
/// sentence with no `¿` or `¡` anywhere in it. The fix puts the opening mark before the first word
/// of the clause it closes: after the sentence before it, a colon or semicolon, or an opening quote
/// or bracket. Nothing is marked when that first word cannot be told (code, a link, only signs).
fn opening_slips(source: &str, code: &[Range<usize>]) -> Vec<RawSlip> {
    let chars: Vec<(usize, char)> = source.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let run = chars[i..]
            .iter()
            .take_while(|(_, ch)| matches!(ch, '?' | '!'))
            .count();
        if run == 0 {
            i += 1;
            continue;
        }
        if let Some(slip) = opening_slip(source, &chars, (i, run)).filter(|slip| {
            outside_code(code, slip.mark.start) && outside_code(code, slip.pieces[0].0.start)
        }) {
            out.push(slip);
        }
        i += run;
    }
    out
}

/// The slip of one run of closing marks at `chars[i..i + run]`, when it closes a sentence that never
/// opened.
fn opening_slip(
    source: &str,
    chars: &[(usize, char)],
    (i, run): (usize, usize),
) -> Option<RawSlip> {
    let (at, first) = chars[i];
    let closes = i > 0
        && !chars[i - 1].1.is_whitespace()
        && !is_escaped(source, at)
        && chars
            .get(i + run)
            .is_none_or(|(_, next)| next.is_whitespace() || AFTER_CLOSING.contains(next));
    if !closes || opened(chars, i) {
        return None;
    }
    let word = first_word(chars, after_opener(chars, clause_start(chars, i), i), i)?;
    let end = chars.get(i + run).map_or(source.len(), |(next, _)| *next);
    let opening = if first == '?' { "¿" } else { "¡" };
    Some(RawSlip {
        kind: SlipKind::Opening,
        mark: at..end,
        pieces: vec![(word..word, opening.to_owned())],
    })
}

/// Whether the sentence that closes at `chars[i]` holds an opening mark: everything back to the end of
/// the sentence before it.
fn opened(chars: &[(usize, char)], i: usize) -> bool {
    (0..i)
        .rev()
        .take_while(|&k| !ends_sentence(chars, k))
        .any(|k| matches!(chars[k].1, '¿' | '¡'))
}

/// Whether `chars[k]` ends a sentence: a `.`, `?` or `!` followed, past any closing quote or bracket,
/// by a space or the end of the block.
fn ends_sentence(chars: &[(usize, char)], k: usize) -> bool {
    if !matches!(chars[k].1, '.' | '?' | '!') {
        return false;
    }
    chars[k + 1..]
        .iter()
        .find(|(_, ch)| !matches!(ch, '»' | '”' | '"' | '’' | ')' | ']' | '*' | '_'))
        .is_none_or(|(_, ch)| ch.is_whitespace())
}

/// Where the clause that closes at `chars[i]` starts: after the sentence before it, a colon or a
/// semicolon, or an opening quote or bracket; at the block's start when there is none.
fn clause_start(chars: &[(usize, char)], i: usize) -> usize {
    (0..i)
        .rev()
        .find(|&k| ends_sentence(chars, k) || opens_clause(chars, k))
        .map_or(0, |k| k + 1)
}

/// Words that open a sentence with a short phrase before a comma, as in «Si quieres, ¿vienes?».
const OPENERS: &[&str] = &[
    "si", "cuando", "mientras", "aunque", "como", "pues", "bueno", "entonces", "oye", "mira",
    "vale", "bien", "ahora", "luego", "ayer", "hoy", "mañana", "además", "claro", "dime",
    "perdona",
];

/// The longest phrase before the comma that still reads as an opener.
const OPENER_WORDS: usize = 6;

/// Where the question starts when its clause opens with a short phrase and a comma, as in «Si
/// quieres, ¿vienes?» or «Nora, ¿vienes?»: after that comma. The phrase is one word (a name, an
/// adverb) or starts with one of the [`OPENERS`], and no other comma comes before it. Anywhere else
/// the question is taken to start with its clause, and the author moves the mark.
fn after_opener(chars: &[(usize, char)], start: usize, end: usize) -> usize {
    let Some(comma) = (start..end).rev().find(|&k| chars[k].1 == ',') else {
        return start;
    };
    let spaced = chars
        .get(comma + 1)
        .is_some_and(|(_, ch)| ch.is_whitespace());
    let before: String = chars[start..comma].iter().map(|(_, ch)| *ch).collect();
    let words: Vec<&str> = before
        .split_whitespace()
        .map(|word| word.trim_matches(|ch: char| BEFORE_WORD.contains(&ch)))
        .filter(|word| !word.is_empty())
        .collect();
    let opens = words.len() == 1
        || words.first().is_some_and(|word| {
            OPENERS.contains(&word.to_lowercase().as_str()) && words.len() <= OPENER_WORDS
        });
    if spaced
        && opens
        && !before.contains(',')
        && words
            .iter()
            .all(|word| word.chars().all(char::is_alphanumeric))
    {
        comma + 1
    } else {
        start
    }
}

/// Whether `chars[k]` opens a clause inside a sentence: a colon or semicolon before a space, «, “, (,
/// or a straight quote that opens (a space or nothing before it, a word after it).
fn opens_clause(chars: &[(usize, char)], k: usize) -> bool {
    let next = chars.get(k + 1).map(|(_, ch)| *ch);
    match chars[k].1 {
        ':' | ';' => next.is_some_and(char::is_whitespace),
        '«' | '“' | '(' => true,
        '"' => {
            (k == 0 || chars[k - 1].1.is_whitespace()) && next.is_some_and(|ch| !ch.is_whitespace())
        }
        _ => false,
    }
}

/// The byte where the first word of a clause starts, past spaces, a dialogue dash and opening marks;
/// none when what comes first is not a letter or a digit, or the clause holds no word before `end`.
fn first_word(chars: &[(usize, char)], from: usize, end: usize) -> Option<usize> {
    let (at, ch) = chars[from..end]
        .iter()
        .find(|(_, ch)| !ch.is_whitespace() && !BEFORE_WORD.contains(ch))?;
    ch.is_alphanumeric().then_some(*at)
}

/// A `"` preceded by an odd number of backslashes is escaped, not a slip.
fn is_escaped(source: &str, at: usize) -> bool {
    source[..at]
        .bytes()
        .rev()
        .take_while(|b| *b == b'\\')
        .count()
        % 2
        == 1
}

/// The byte ranges of every inline code span in `source`: a run of backticks and the content they enclose.
fn code_spans(source: &str) -> Vec<Range<usize>> {
    let bytes = source.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let open = run_of(bytes, i, b'`');
        let close = closing_run_of(bytes, i + open, open);
        if close > i + open {
            spans.push(i..close);
            i = close;
        } else {
            i += open;
        }
    }
    spans
}

fn run_of(bytes: &[u8], at: usize, ch: u8) -> usize {
    bytes[at..].iter().take_while(|b| **b == ch).count()
}

fn closing_run_of(bytes: &[u8], from: usize, open: usize) -> usize {
    let mut j = from;
    while j < bytes.len() {
        if bytes[j] != b'`' {
            j += 1;
            continue;
        }
        let run = run_of(bytes, j, b'`');
        if run == open {
            return j + run;
        }
        j += run;
    }
    from
}

/// Whether `pos` in the source lies outside every code span.
fn outside_code(spans: &[Range<usize>], pos: usize) -> bool {
    !spans.iter().any(|span| span.contains(&pos))
}

// ── Placing a slip on the shown text ────────────────────────────────────────────────────────────

/// The shown characters of a block with the source bytes each stands for.
struct PlainMap(crate::base::offsets::TextOffsets);

impl PlainMap {
    fn of(document: &Document, block: &Block) -> Self {
        let source = document.text_of(block);
        let chars: Vec<(char, Range<usize>)> = match block.kind.as_source() {
            BlockKind::Paragraph => document.plain_map_of(block),
            BlockKind::Fixed { .. } | BlockKind::Rich => source
                .char_indices()
                .map(|(at, c)| (c, at..at + c.len_utf8()))
                .collect(),
        };
        Self(crate::base::offsets::TextOffsets::from_char_ends(
            chars.into_iter().map(|(ch, source)| (ch, source.end)),
        ))
    }

    fn range(&self, bytes: &Range<usize>) -> Range<usize> {
        self.0.units_at(bytes.start)..self.0.units_at(bytes.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The source with every slip's pieces spliced in, last first, so the offsets stay valid.
    fn fixed(source: &str, slips: &[Slip]) -> String {
        let mut pieces: Vec<&Piece> = slips.iter().flat_map(|slip| &slip.pieces).collect();
        pieces.sort_by_key(|piece| std::cmp::Reverse(piece.source.start));
        let mut out = source.to_owned();
        for piece in pieces {
            out.replace_range(piece.source.clone(), &piece.replacement);
        }
        out
    }

    fn kinds(slips: &[Slip]) -> Vec<SlipKind> {
        slips.iter().map(|slip| slip.kind).collect()
    }

    const FRONT: &str = "---\ntype: Branch\ntitle: \"La marea\"  dos\n---\n\n";

    const RICH: &str = "# El faro...\n\nLa luz.\n\n- Iris dijo  hola\n- Theo \"calla\"\n\n> -Nora sube...\n\n| Quién | Dónde |\n|---|---|\n| Iris | el  faro |\n\n- sal\n";

    /// marks-in-rich-blocks: the slips in the words of a heading, a list, a quote and a table are found where
    /// the editor shows them, on the lines of the block's shown text.
    #[test]
    fn the_words_of_headings_lists_quotes_and_tables_are_checked_where_they_are_shown() {
        let doc = Document::parse(format!("{FRONT}{RICH}"));
        let slips: Vec<_> = check(&doc).into_iter().filter(|slip| slip.rich).collect();
        let found: Vec<_> = slips
            .iter()
            .map(|slip| {
                let block = doc
                    .blocks()
                    .iter()
                    .position(|b| b.id == slip.block_id)
                    .unwrap_or(99);
                (block, slip.kind, slip.mark.clone())
            })
            .collect();
        assert_eq!(
            found,
            [
                (0, SlipKind::Dots, 7..10),
                (2, SlipKind::Space, 9..11),
                (2, SlipKind::Quotes, 21..28),
                (3, SlipKind::Dash, 0..1),
                (3, SlipKind::Dots, 10..13),
                (4, SlipKind::Space, 19..21),
            ]
        );
    }

    #[test]
    fn a_fix_in_a_list_a_quote_and_a_table_changes_only_those_words() -> Result<(), EditError> {
        let source = format!("{FRONT}{RICH}");
        let doc = Document::parse(source.clone());
        let fixed = fix_rich(&doc, &check(&doc))?;
        let want = source
            .replace("# El faro...", "# El faro…")
            .replace("dijo  hola", "dijo hola")
            .replace("\"calla\"", "«calla»")
            .replace("> -Nora sube...", "> —Nora sube…")
            .replace("el  faro", "el faro");
        assert_eq!(fixed.source(), want);
        Ok(())
    }

    #[test]
    fn a_list_item_that_may_be_speech_still_turns_into_a_dash_line() {
        let source = format!("{FRONT}- ¿Piensas quedarte callada?\n");
        let doc = Document::parse(source);
        let slips = check(&doc);
        assert_eq!(kinds(&slips), vec![SlipKind::Dash]);
        assert!(!slips[0].rich);
    }

    #[test]
    fn code_and_inline_code_are_not_checked() {
        let doc = Document::parse(format!("{FRONT}# El `a...b` sale\n\n```\nx...\n```\n"));
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn finds_two_dashes_and_a_pair_of_quotes() {
        let doc = Document::parse(format!(
            "{FRONT}-Esta noche no subo al faro.\n\nAllí decía \"el Faro\" en letras rojas.\n\n- ¿Piensas quedarte callada?\n"
        ));
        let slips = check(&doc);
        assert_eq!(
            kinds(&slips),
            vec![SlipKind::Dash, SlipKind::Quotes, SlipKind::Dash]
        );
    }

    #[test]
    fn fix_joins_the_dash_to_the_word_and_keeps_every_other_byte() {
        let source = format!(
            "{FRONT}-Esta noche no subo al faro.\n\nAllí decía \"el Faro\" en letras rojas.\n\n- ¿Piensas quedarte callada?\n"
        );
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        let want = source
            .replace("-Esta noche", "—Esta noche")
            .replace("\"el Faro\"", "«el Faro»")
            .replace("- ¿Piensas", "—¿Piensas");
        assert_eq!(fixed(&source, &slips), want);
    }

    #[test]
    fn finds_dots_and_a_doubled_space_but_leaves_the_list_and_the_break() {
        let doc = Document::parse(format!(
            "{FRONT}--No lo sé...\n\n- ¿Vienes?\n\nLa campana  sonó.\n\nIris dijo que *nunca* volvería, y **Vance** tampoco.\n\n- sal\n- velas\n\n---\n\nAl día siguiente el mar estaba quieto.  \nLa barca seguía amarrada.\n"
        ));
        let slips = check(&doc);
        assert_eq!(
            kinds(&slips),
            vec![
                SlipKind::Dash,
                SlipKind::Dots,
                SlipKind::Dash,
                SlipKind::Space
            ]
        );
    }

    #[test]
    fn fix_of_dots_dash_and_space_keeps_the_list_the_break_and_the_line_break() {
        let source = format!(
            "{FRONT}--No lo sé...\n\n- ¿Vienes?\n\nLa campana  sonó.\n\n- sal\n- velas\n\n---\n\nAl día siguiente el mar estaba quieto.  \nLa barca seguía amarrada.\n"
        );
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        let want = source
            .replace("--No lo sé...", "—No lo sé…")
            .replace("- ¿Vienes?", "—¿Vienes?")
            .replace("La campana  sonó.", "La campana sonó.");
        assert_eq!(fixed(&source, &slips), want);
    }

    #[test]
    fn a_part_that_follows_the_norm_has_no_slips() {
        let doc = Document::parse(format!(
            "{FRONT}—¿Has visto la balsa? —preguntó Nora.\n\n—Todavía no —dijo Iris—. Pero el viento ha cambiado.\n\nUn ingeniero franco-alemán habló de un pacto teórico-práctico.\n\nLeyó «Prohibido amarrar» y dijo «no»…\n"
        ));
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn a_one_item_list_between_blank_lines_reads_as_dialogue() {
        let doc = Document::parse(format!("{FRONT}- ¿Vienes?\n"));
        assert_eq!(kinds(&check(&doc)), vec![SlipKind::Dash]);
    }

    #[test]
    fn leading_and_trailing_spaces_and_hyphen_lines_are_not_slips() {
        let doc = Document::parse(format!(
            "{FRONT}Una frase que se parte,\n  y sigue sangrada.\n\nLa primera línea,  \ncontinúa aquí.\n\n---\n\n-----\n"
        ));
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn the_front_matter_is_never_checked() {
        let doc = Document::parse("---\ntitle: \"La marea\"  dos\nx-otra: { nota: \"uno  dos\" }\n---\n\nTodo en orden.\n".to_owned());
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn a_doubled_space_inside_a_word_pair_is_marked_where_it_sits() {
        let doc = Document::parse(format!("{FRONT}La campana  sonó.\n"));
        let slips = check(&doc);
        assert_eq!(slips.len(), 1);
        let block = &doc.blocks()[0];
        let text = doc.text_of(block);
        let mark = &slips[0].mark;
        assert_eq!(&text[mark.clone()], "  ");
    }

    #[test]
    fn the_spaces_after_a_dialogue_dash_belong_to_the_dash_slip() {
        let source = format!("{FRONT}-   ¿Y la boya?\n\n--   Cuidado con la boya.\n");
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        assert_eq!(kinds(&slips), vec![SlipKind::Dash, SlipKind::Dash]);
        let want = source
            .replace("-   ¿Y la boya?", "—¿Y la boya?")
            .replace("--   Cuidado con la boya.", "—Cuidado con la boya.");
        assert_eq!(fixed(&source, &slips), want);
    }

    #[test]
    fn a_doubled_space_between_words_of_a_dialogue_line_is_still_a_slip() {
        let doc = Document::parse(format!("{FRONT}-Sube,  Nora, que sube la marea.\n"));
        assert_eq!(kinds(&check(&doc)), vec![SlipKind::Dash, SlipKind::Space]);
    }

    #[test]
    fn the_mark_of_a_dash_covers_only_the_dashes() {
        let source = format!("{FRONT}-- ¿Dónde está la boya?\n");
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        assert_eq!(slips.len(), 1);
        let text = doc.text_of(&doc.blocks()[0]);
        assert_eq!(&text[slips[0].mark.clone()], "--");
        assert_eq!(
            fixed(&source, &slips),
            source.replace("-- ¿Dónde", "—¿Dónde")
        );
    }

    #[test]
    fn a_fenced_code_block_keeps_its_quotes_and_dashes() {
        let source = format!("{FRONT}```\nconst flag = \"--help\";\n```\n");
        let doc = Document::parse(source.clone());
        assert!(check(&doc).is_empty());
        assert_eq!(fixed(&source, &check(&doc)), source);
    }

    #[test]
    fn an_indented_code_block_keeps_its_quotes() {
        let source = format!("{FRONT}    const flag = \"--help\";\n");
        let doc = Document::parse(source.clone());
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn a_dash_scene_break_is_not_dialogue() {
        let source = format!("{FRONT}Una escena.\n\n- - -\n\nOtra escena.\n");
        let doc = Document::parse(source.clone());
        assert!(check(&doc).is_empty());
        assert_eq!(fixed(&source, &check(&doc)), source);
    }

    /// Row 35 of the backlog (marks-in-rich-blocks) replaces what these two checks once said, that a
    /// heading, a quote and a list were left alone whole: their words are checked where they are shown.
    #[test]
    fn a_heading_and_a_quote_are_checked_in_their_words_and_keep_their_marks()
    -> Result<(), EditError> {
        let source = format!("{FRONT}# Un \"título\"\n\n> Una \"cita\"  doble.\n");
        let doc = Document::parse(source.clone());
        assert_eq!(
            kinds(&check(&doc)),
            vec![SlipKind::Quotes, SlipKind::Space, SlipKind::Quotes]
        );
        let fixed = fix_rich(&doc, &check(&doc))?;
        assert_eq!(
            fixed.source(),
            format!("{FRONT}# Un «título»\n\n> Una «cita» doble.\n")
        );
        Ok(())
    }

    #[test]
    fn a_run_of_list_items_is_checked_in_its_words_and_keeps_its_markers() -> Result<(), EditError>
    {
        let source = format!("{FRONT}- una \"cita\"  doble\n- otra \"cita\"\n");
        let doc = Document::parse(source);
        assert_eq!(
            kinds(&check(&doc)),
            vec![SlipKind::Space, SlipKind::Quotes, SlipKind::Quotes]
        );
        let fixed = fix_rich(&doc, &check(&doc))?;
        assert_eq!(
            fixed.source(),
            format!("{FRONT}- una «cita» doble\n- otra «cita»\n")
        );
        Ok(())
    }

    #[test]
    fn a_hard_wrapped_paragraph_is_still_prose() {
        let source = format!("{FRONT}La campana  sonó,  \ny el mar calló.\n");
        let doc = Document::parse(source.clone());
        assert_eq!(kinds(&check(&doc)), vec![SlipKind::Space]);
    }

    #[test]
    fn a_backslash_escaped_quote_is_not_a_slip() {
        let source = format!("{FRONT}Dijo «el Faro» y luego \\\"el Faro\\\".\n");
        let doc = Document::parse(source);
        let slips = check(&doc);
        // The first pair is «» (already correct), the second has escaped quotes — no slip.
        assert!(slips.is_empty());
    }

    #[test]
    fn escaped_punctuation_inside_a_pair_of_real_quotes_still_counts_those_quotes() {
        let source = format!("{FRONT}Leyó \\\"el Faro\\\", cerró el libro y dijo \"nos vamos\".\n");
        let doc = Document::parse(source);
        let slips = check(&doc);
        assert_eq!(kinds(&slips), vec![SlipKind::Quotes]);
    }

    #[test]
    fn escape_double_backslash_before_quote_is_not_an_escape() {
        let source = format!("{FRONT}\\\\\"el Faro\"\n");
        let doc = Document::parse(source);
        let slips = check(&doc);
        // \\ is an escaped backslash, so the \" is a real quote pair
        assert_eq!(kinds(&slips), vec![SlipKind::Quotes]);
    }

    #[test]
    fn quotes_inside_an_inline_code_span_are_not_slips() {
        let source = format!("{FRONT}Ejecuta `print(\"hola\")` y luego lee \"el Faro\".\n");
        let doc = Document::parse(source);
        let slips = check(&doc);
        // Only the real quotes outside the code span, never the ones inside backticks.
        assert_eq!(kinds(&slips), vec![SlipKind::Quotes]);
    }

    #[test]
    fn a_quotation_split_by_a_hard_wrapped_line_is_one_pair() {
        let source = format!("{FRONT}Nora dijo \"el faro está\nlejos\" y calló.\n");
        let slips = check(&Document::parse(source.clone()));
        assert_eq!(kinds(&slips), vec![SlipKind::Quotes]);
        assert_eq!(
            fixed(&source, &slips),
            format!("{FRONT}Nora dijo «el faro está\nlejos» y calló.\n")
        );
    }

    #[test]
    fn a_missing_quote_never_turns_the_pairs_after_it_round() {
        for (written, want) in [
            (
                "Dijo \"uno y calló.\n\"Dos\", respondió.",
                "Dijo \"uno y calló.\n«Dos», respondió.",
            ),
            (
                "Dijo uno\" y calló.\n\"Dos\", respondió.",
                "Dijo uno\" y calló.\n«Dos», respondió.",
            ),
            (
                "Dijo \"uno y luego \"dos\" y \"tres\".",
                "Dijo \"uno y luego «dos» y «tres».",
            ),
            (
                "\"¿Uno?\", y *\"dos\"* (\"tres\").",
                "«¿Uno?», y *«dos»* («tres»).",
            ),
            ("\"*Uno*\" y \"…dos…\".", "«*Uno*» y «…dos…»."),
            ("Dijo \" uno \" y calló.", "Dijo « uno » y calló."),
        ] {
            let source = format!("{FRONT}{written}\n");
            let slips = check(&Document::parse(source.clone()));
            let quotes: Vec<Slip> = slips
                .into_iter()
                .filter(|slip| slip.kind == SlipKind::Quotes)
                .collect();
            assert_eq!(fixed(&source, &quotes), format!("{FRONT}{want}\n"));
        }
    }

    #[test]
    fn straight_quotes_pair_across_the_lines_of_one_paragraph_only() {
        // Three quotes in one paragraph: the third is left alone; the next paragraph pairs by itself.
        let source =
            format!("{FRONT}Dijo \"uno\" y luego \"dos\ntres.\n\nOtra \"cuatro\" parte.\n");
        let slips = check(&Document::parse(source.clone()));
        assert_eq!(kinds(&slips), vec![SlipKind::Quotes, SlipKind::Quotes]);
        assert_eq!(
            fixed(&source, &slips),
            format!("{FRONT}Dijo «uno» y luego \"dos\ntres.\n\nOtra «cuatro» parte.\n")
        );
    }

    #[test]
    fn a_quote_in_a_code_span_does_not_pair_with_one_outside_it() {
        let source = format!("{FRONT}Usa `a\"b` y \"el\nFaro\".\n");
        let slips = check(&Document::parse(source.clone()));
        assert_eq!(kinds(&slips), vec![SlipKind::Quotes]);
        assert_eq!(
            fixed(&source, &slips),
            format!("{FRONT}Usa `a\"b` y «el\nFaro».\n")
        );
    }

    #[test]
    fn a_dash_in_a_code_span_on_a_later_line_is_not_a_slip() {
        let source =
            format!("{FRONT}Primera línea del párrafo, larga y sin más.\nUsa `--quiet` aquí.\n");
        assert!(check(&Document::parse(source)).is_empty());
    }

    #[test]
    fn dashes_and_dots_inside_a_code_span_are_not_slips() {
        let source = format!("{FRONT}El flag `--quiet` y la ruta `./...` no son desliz.\n");
        let doc = Document::parse(source);
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn a_question_or_an_exclamation_without_its_opening_mark_is_a_slip_and_the_fix_opens_it() {
        let source = format!(
            "{FRONT}—Vienes? —preguntó Nora.\n\nLe dijo: ven conmigo!\n\nEl mar estaba quieto. Lo has visto?\n"
        );
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        assert_eq!(
            kinds(&slips),
            vec![SlipKind::Opening, SlipKind::Opening, SlipKind::Opening]
        );
        let want = source
            .replace("—Vienes?", "—¿Vienes?")
            .replace("Le dijo: ven", "Le dijo: ¡ven")
            .replace("quieto. Lo has", "quieto. ¿Lo has");
        assert_eq!(fixed(&source, &slips), want);
        // The mark is the closing sign, in the shown text's UTF-16 units: «—Vienes» is seven.
        assert_eq!(slips[0].mark, 7..8);
    }

    #[test]
    fn a_question_that_starts_after_a_short_opener_and_a_comma_is_opened_there() {
        let source = format!(
            "{FRONT}Si quieres, vienes?\n\n—Nora, vienes? —preguntó.\n\nCuando llegues a casa, me llamas?\n\nEl mar estaba quieto, lo has visto?\n\nRojo, azul, vienes?\n\nDime, Pedro, cuándo vienes?\n"
        );
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        assert_eq!(slips.len(), 6);
        let want = source
            .replace("Si quieres, vienes", "Si quieres, ¿vienes")
            .replace("—Nora, vienes", "—Nora, ¿vienes")
            .replace("a casa, me", "a casa, ¿me")
            // Not a short opener: the question is taken to start with its clause, and she moves the mark.
            .replace("El mar", "¿El mar")
            .replace("Rojo,", "¿Rojo,")
            .replace("Dime,", "¿Dime,");
        assert_eq!(fixed(&source, &slips), want);
    }

    #[test]
    fn an_opening_mark_anywhere_in_the_sentence_is_enough() {
        let doc = Document::parse(format!(
            "{FRONT}—¿Vienes? —preguntó Nora—. ¡Ay!\n\nSi quieres, ¿vienes conmigo?\n\n¿Y… vienes o no vienes?\n\n¿Qué dices?!\n\n¿Vienes\nconmigo esta noche?\n\n—¿Vienes —dijo ella— o no?\n"
        ));
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn the_opening_mark_goes_inside_the_quote_or_the_emphasis_that_holds_the_question() {
        let source = format!(
            "{FRONT}Dijo «vienes?» y se fue.\n\n*Qué frío!*\n\n—Vienes —dijo ella— o no?\n\nLe preguntó \"vienes?\" a gritos.\n"
        );
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        assert_eq!(
            kinds(&slips),
            vec![
                SlipKind::Opening,
                SlipKind::Opening,
                SlipKind::Opening,
                SlipKind::Quotes,
                SlipKind::Opening
            ]
        );
        let want = source
            .replace("«vienes?»", "«¿vienes?»")
            .replace("*Qué frío!*", "*¡Qué frío!*")
            .replace("—Vienes —dijo", "—¿Vienes —dijo")
            .replace("\"vienes?\"", "«¿vienes?»");
        assert_eq!(fixed(&source, &slips), want);
    }

    #[test]
    fn a_mark_that_does_not_close_a_sentence_or_sits_in_code_is_left_alone() {
        let doc = Document::parse(format!(
            "{FRONT}Mira [el enlace](https://ejemplo.org/?q=1) y la ruta `¿quién? ls -la?`.\n\nEl comando `vienes?` no.\n\nUn signo suelto ? en medio.\n\n—…?\n\nEscribe \\?que no.\n"
        ));
        assert!(check(&doc).is_empty(), "{:?}", check(&doc));
    }

    #[test]
    fn a_question_closed_on_another_line_of_the_same_paragraph_is_one_sentence() {
        let source = format!("{FRONT}Vienes\nconmigo esta noche?\n");
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        assert_eq!(kinds(&slips), vec![SlipKind::Opening]);
        assert_eq!(
            fixed(&source, &slips),
            source.replace("Vienes\n", "¿Vienes\n")
        );
    }

    #[test]
    fn a_code_span_with_spaces_and_a_doubled_space_outside_gets_only_the_outside_slip() {
        let source = format!("{FRONT}El comando `ls  --color` y la  salida.\n");
        let doc = Document::parse(source);
        let slips = check(&doc);
        // Only the doubled space outside the code span.
        assert_eq!(kinds(&slips), vec![SlipKind::Space]);
    }
}
