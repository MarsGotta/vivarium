//! The Spanish norm rules: the four slips a deterministic check warns about, and the one-step fix
//! for each. No model and no network — the same text always gives the same slips.
//!
//! A slip is found in the block's source bytes and placed twice: on the source, so the fix is a
//! splice that keeps every byte outside it, and on the text the editor shows (UTF-16 code units),
//! so the underline and the editor's own fix land on the same stretch.

use std::ops::Range;

use crate::blocks::fixed_is_prose;
use crate::document::{Block, BlockKind, Document};
use crate::inline::plain_map;
use crate::lines::lines;

/// Which of the four norm slips a warning is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlipKind {
    /// A dialogue line opening with `-` or `--` instead of an em dash.
    Dash,
    /// A pair of straight double quotes instead of «».
    Quotes,
    /// Three dots instead of an ellipsis.
    Dots,
    /// Two or more spaces between two words.
    Space,
}

/// One replacement a fix makes: the source bytes it splices, the shown text it covers, and what
/// goes there instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// The bytes of the file the replacement takes the place of.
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
    let prose = match block.kind {
        BlockKind::Paragraph => true,
        BlockKind::Fixed { rule: true } => false,
        BlockKind::Fixed { rule: false } => fixed_is_prose(source),
    };
    if !prose {
        return Vec::new();
    }
    let map = PlainMap::of(block, source);
    let base = document.start_of(block);
    raw_slips(source)
        .into_iter()
        .map(|raw| raw.into_slip(block.id.clone(), &map, base))
        .collect()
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
        }
    }
}

fn raw_slips(source: &str) -> Vec<RawSlip> {
    let all = lines(source);
    let code = code_spans(source);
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
                .filter(|slip| in_code(&code, line.start + slip.mark.start)),
        );
    }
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
    out.extend(quote_slips(text, offset));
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

/// Each pair of straight double quotes becomes «»; an unpaired quote is left alone. A backslash-escaped
/// quote is not a slip: the bytes `\"` in the source show a plain `"` character, not an opening or closing one.
fn quote_slips(text: &str, offset: usize) -> Vec<RawSlip> {
    let quotes: Vec<usize> = text
        .char_indices()
        .filter(|(at, c)| *c == '"' && !is_escaped(text, *at))
        .map(|(at, _)| at)
        .collect();
    quotes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[open, close]| RawSlip {
            kind: SlipKind::Quotes,
            mark: offset + open..offset + close + 1,
            pieces: vec![
                (offset + open..offset + open + 1, "«".to_owned()),
                (offset + close..offset + close + 1, "»".to_owned()),
            ],
        })
        .collect()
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

/// Whether `pos` in the source lies inside a code span.
fn in_code(spans: &[Range<usize>], pos: usize) -> bool {
    !spans.iter().any(|span| span.contains(&pos))
}

// ── Placing a slip on the shown text ────────────────────────────────────────────────────────────

/// The shown characters of a block with the source bytes each stands for, and the running count of
/// UTF-16 code units, so a source byte offset can be read as a shown-text offset.
struct PlainMap {
    /// Each entry: where a shown character's source bytes end, and the UTF-16 units up to there.
    ends: Vec<(usize, usize)>,
}

impl PlainMap {
    fn of(block: &Block, source: &str) -> Self {
        let chars: Vec<(char, Range<usize>)> = match block.kind {
            BlockKind::Paragraph => plain_map(source),
            BlockKind::Fixed { .. } => source
                .char_indices()
                .map(|(at, c)| (c, at..at + c.len_utf8()))
                .collect(),
        };
        let mut units = 0;
        let ends = chars
            .into_iter()
            .map(|(c, src)| {
                units += c.len_utf16();
                (src.end, units)
            })
            .collect();
        Self { ends }
    }

    fn range(&self, bytes: &Range<usize>) -> Range<usize> {
        self.at(bytes.start)..self.at(bytes.end)
    }

    fn at(&self, byte: usize) -> usize {
        let n = self.ends.partition_point(|(end, _)| *end <= byte);
        self.ends[..n].last().map_or(0, |(_, units)| *units)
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
        let source = format!("{FRONT}-- Dónde está la boya?\n");
        let doc = Document::parse(source.clone());
        let slips = check(&doc);
        assert_eq!(slips.len(), 1);
        let text = doc.text_of(&doc.blocks()[0]);
        assert_eq!(&text[slips[0].mark.clone()], "--");
        assert_eq!(fixed(&source, &slips), source.replace("-- Dónde", "—Dónde"));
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

    #[test]
    fn a_heading_and_a_quote_keep_their_quotes() {
        let source = format!("{FRONT}# Un \"título\"\n\n> Una \"cita\"  doble.\n");
        let doc = Document::parse(source.clone());
        assert!(check(&doc).is_empty());
    }

    #[test]
    fn a_run_of_list_items_keeps_its_quotes_and_spaces() {
        let source = format!("{FRONT}- una \"cita\"  doble\n- otra \"cita\"\n");
        let doc = Document::parse(source.clone());
        assert!(check(&doc).is_empty());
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
    fn dashes_and_dots_inside_a_code_span_are_not_slips() {
        let source = format!("{FRONT}El flag `--quiet` y la ruta `./...` no son desliz.\n");
        let doc = Document::parse(source);
        assert!(check(&doc).is_empty());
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
