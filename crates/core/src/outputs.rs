//! The outputs of a part: an HTML file ready to paste in Wattpad and a PDF to read on the phone,
//! both made from the same text.
//!
//! The part's title, its scene markers and its notes never reach an output. A marker or a note is
//! an HTML comment (any `<!-- … -->`, on a line of its own or inside a line), or a block quote
//! that opens with «Nota». The title is the heading that opens the text. What is left is the
//! author's prose, byte for byte in its words.

use unicode_normalization::UnicodeNormalization;

use crate::blocks::fixed_is_prose;
use crate::inline::publishing_runs;
use crate::publishing::escape_html;
use crate::{BlockKind, Document, Run};

/// One piece of an output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputBlock {
    /// A paragraph of prose.
    Paragraph(Vec<Run>),
    /// A break between scenes.
    Rule,
}

/// The source with every HTML comment taken out, one that spans lines included; a comment that
/// opens and never closes takes the rest of the text, as a Markdown reader reads it. A line that
/// held nothing but comments goes with its line ending, so no blank line is left where a marker
/// stood.
fn without_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("<!--") {
        let before = &rest[..start];
        let line_start = before.rfind('\n').map_or(0, |at| at + 1);
        let alone_before = before[line_start..].trim().is_empty();
        let end = rest[start..]
            .find("-->")
            .map_or(rest.len(), |at| start + at + 3);
        let after = &rest[end..];
        let line_end = after.find('\n').unwrap_or(after.len());
        let alone_after = after[..line_end].trim().is_empty();
        if alone_before && alone_after {
            out.push_str(&before[..line_start]);
            rest = &after[(line_end + 1).min(after.len())..];
        } else {
            out.push_str(before);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Whether a block is a note of the author's: a block quote that opens with «Nota».
fn is_note(text: &str) -> bool {
    let rest = text.trim_start();
    rest.strip_prefix('>').is_some_and(|quoted| {
        quoted
            .trim_start_matches([' ', '*', '_'])
            .to_lowercase()
            .starts_with("nota")
    })
}

fn is_heading(text: &str) -> bool {
    let rest = text.trim_start();
    let hashes = rest.chars().take_while(|ch| *ch == '#').count();
    (1..=6).contains(&hashes) && rest[hashes..].starts_with([' ', '\t'])
}

fn heading_text(text: &str) -> &str {
    text.trim_start().trim_start_matches('#').trim()
}

impl Document {
    /// The pieces of this part's outputs, in order: the prose with no title, no scene marker and no
    /// note.
    #[must_use]
    pub fn output_blocks(&self) -> Vec<OutputBlock> {
        let clean = Document::parse(without_comments(self.body()));
        clean
            .blocks()
            .iter()
            .enumerate()
            .filter_map(|(at, block)| output_block(block.kind, clean.text_of(block), at == 0))
            .collect()
    }
}

/// What one block of the text becomes in an output, or nothing when it is a title or a note.
fn output_block(kind: BlockKind, source: &str, opening: bool) -> Option<OutputBlock> {
    let prose = |runs| Some(OutputBlock::Paragraph(runs));
    match kind {
        BlockKind::Paragraph => prose(publishing_runs(source)),
        BlockKind::Fixed { rule: true } => Some(OutputBlock::Rule),
        BlockKind::Fixed { rule: false } if fixed_is_prose(source) => {
            prose(publishing_runs(source))
        }
        BlockKind::Fixed { rule: false } if is_note(source) => None,
        BlockKind::Fixed { rule: false } if is_heading(source) => {
            (!opening).then(|| OutputBlock::Paragraph(plain(heading_text(source))))
        }
        BlockKind::Fixed { rule: false } => prose(plain(source)),
    }
}

fn plain(text: &str) -> Vec<Run> {
    vec![Run {
        text: text.to_owned(),
        bold: false,
        italic: false,
    }]
}

/// The HTML file of a part: its paragraphs, ready to paste in Wattpad.
#[must_use]
pub fn html_output(blocks: &[OutputBlock]) -> String {
    let mut html = String::from(
        "<!DOCTYPE html>\n<html lang=\"es\">\n<head><meta charset=\"utf-8\"></head>\n<body>\n",
    );
    for block in blocks {
        match block {
            OutputBlock::Rule => html.push_str("<hr>\n"),
            OutputBlock::Paragraph(runs) => {
                html.push_str("<p>");
                for run in runs {
                    let (open, close) = match (run.bold, run.italic) {
                        (true, true) => ("<strong><em>", "</em></strong>"),
                        (true, false) => ("<strong>", "</strong>"),
                        (false, true) => ("<em>", "</em>"),
                        (false, false) => ("", ""),
                    };
                    html.push_str(open);
                    escape_html(&run.text, &mut html);
                    html.push_str(close);
                }
                html.push_str("</p>\n");
            }
        }
    }
    html.push_str("</body>\n</html>\n");
    html
}

// ---- PDF -------------------------------------------------------------------------------------

/// A phone-shaped page, 4.5 by 8 inches, in points.
const PAGE_WIDTH: f64 = 324.0;
const PAGE_HEIGHT: f64 = 576.0;
const MARGIN_X: f64 = 28.0;
const MARGIN_TOP: f64 = 36.0;
const MARGIN_BOTTOM: f64 = 36.0;
const SIZE: f64 = 12.0;
const LEADING: f64 = 17.0;
const PARAGRAPH_GAP: f64 = 7.0;

/// One word or space of a line, in a face.
struct Piece {
    text: String,
    face: usize,
    width: f64,
}

/// Times-Roman widths in thousandths of an em, for the characters a Spanish text holds; any other is 500.
const WIDTHS: [(&str, u32); 14] = [
    (" .,'", 250),
    ("acez¿?", 444),
    ("bdhknopquvxyg0123456789«»–", 500),
    ("fr-()!¡I‘’", 333),
    ("ijlt:;", 278),
    ("m", 778),
    ("s", 389),
    ("wADGHKNOQUVXY", 722),
    ("CRB", 667),
    ("\"“”", 408),
    ("—…", 1000),
    ("ELTZ", 611),
    ("FPSJ", 500),
    ("MW", 900),
];

fn width_of(ch: char) -> f64 {
    let base = ch.nfd().next().unwrap_or(ch);
    let units = WIDTHS
        .iter()
        .find(|(chars, _)| chars.contains(base))
        .map_or(500, |(_, units)| *units);
    f64::from(units)
}

fn text_width(text: &str, face: usize) -> f64 {
    let bold = if face % 2 == 1 { 1.04 } else { 1.0 };
    text.chars().map(width_of).sum::<f64>() * SIZE / 1000.0 * bold
}

/// The byte WinAnsiEncoding gives a character, or `?` when the encoding has none.
fn win_ansi(ch: char) -> u8 {
    match ch {
        '\u{20}'..='\u{7e}' | '\u{a0}'..='\u{ff}' => ch as u32 as u8,
        '—' => 0x97,
        '–' => 0x96,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '…' => 0x85,
        '•' => 0x95,
        _ => b'?',
    }
}

/// A PDF string of the text, with every byte outside plain ASCII written as an octal escape.
fn pdf_string(text: &str) -> String {
    let mut out = String::from("(");
    for byte in text.chars().map(win_ansi) {
        match byte {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(char::from(byte));
            }
            0x20..=0x7e => out.push(char::from(byte)),
            _ => out.push_str(&format!("\\{byte:03o}")),
        }
    }
    out.push(')');
    out
}

/// The pieces of a paragraph: words and spaces in their faces, with a line break where the text has one.
fn pieces(runs: &[Run]) -> Vec<Option<Piece>> {
    let mut out = Vec::new();
    for run in runs {
        let face = usize::from(run.italic) + 2 * usize::from(run.bold);
        let mut word = String::new();
        let flush = |word: &mut String, out: &mut Vec<Option<Piece>>| {
            if !word.is_empty() {
                let text = std::mem::take(word);
                out.push(Some(Piece {
                    width: text_width(&text, face),
                    text,
                    face,
                }));
            }
        };
        for ch in run.text.chars() {
            match ch {
                '\r' => {}
                '\n' => {
                    flush(&mut word, &mut out);
                    out.push(None);
                }
                ch if ch.is_whitespace() => {
                    flush(&mut word, &mut out);
                    let text = " ".to_owned();
                    out.push(Some(Piece {
                        width: text_width(&text, face),
                        text,
                        face,
                    }));
                }
                ch => word.push(ch),
            }
        }
        flush(&mut word, &mut out);
    }
    out
}

/// A line of a page: where it starts and its pieces.
struct Line {
    x: f64,
    pieces: Vec<Piece>,
}

impl Line {
    fn empty() -> Self {
        Line {
            x: MARGIN_X,
            pieces: Vec::new(),
        }
    }
}

/// The pages being laid out: each holds its lines with the height they stand at.
struct Pages {
    done: Vec<Vec<(f64, Line)>>,
    y: f64,
}

impl Pages {
    fn new() -> Self {
        Pages {
            done: vec![Vec::new()],
            y: PAGE_HEIGHT - MARGIN_TOP,
        }
    }

    /// Puts a line on the page, on a new one when it does not fit, and leaves `gap` after it.
    fn place(&mut self, line: Line, gap: f64) {
        if self.y - LEADING < MARGIN_BOTTOM {
            self.done.push(Vec::new());
            self.y = PAGE_HEIGHT - MARGIN_TOP;
        }
        self.y -= LEADING;
        if let Some(page) = self.done.last_mut() {
            page.push((self.y, line));
        }
        self.y -= gap;
    }
}

/// The lines of a paragraph, broken at the page's width and wherever the text breaks a line.
fn paragraph_lines(runs: &[Run]) -> Vec<Line> {
    let limit = PAGE_WIDTH - 2.0 * MARGIN_X;
    let mut lines: Vec<Line> = Vec::new();
    let mut current = Line::empty();
    let mut used = 0.0;
    for piece in pieces(runs) {
        let Some(piece) = piece else {
            lines.push(std::mem::replace(&mut current, Line::empty()));
            used = 0.0;
            continue;
        };
        let is_space = piece.text == " ";
        if used + piece.width > limit && !current.pieces.is_empty() && !is_space {
            while current.pieces.last().is_some_and(|last| last.text == " ") {
                current.pieces.pop();
            }
            lines.push(std::mem::replace(&mut current, Line::empty()));
            used = 0.0;
        }
        if is_space && current.pieces.is_empty() {
            continue;
        }
        used += piece.width;
        current.pieces.push(piece);
    }
    if !current.pieces.is_empty() {
        lines.push(current);
    }
    lines
}

/// The line that stands for a break between scenes, centred.
fn rule_line() -> Line {
    let text = "*   *   *".to_owned();
    let width = text_width(&text, 0);
    Line {
        x: (PAGE_WIDTH - width) / 2.0,
        pieces: vec![Piece {
            text,
            face: 0,
            width,
        }],
    }
}

/// The lines of every block, cut into pages.
fn pages(blocks: &[OutputBlock]) -> Vec<Vec<(f64, Line)>> {
    let mut pages = Pages::new();
    for block in blocks {
        let lines = match block {
            OutputBlock::Rule => vec![rule_line()],
            OutputBlock::Paragraph(runs) => paragraph_lines(runs),
        };
        let count = lines.len();
        for (at, line) in lines.into_iter().enumerate() {
            pages.place(line, if at + 1 == count { PARAGRAPH_GAP } else { 0.0 });
        }
    }
    pages.done
}

const FACES: [&str; 4] = [
    "Times-Roman",
    "Times-Italic",
    "Times-Bold",
    "Times-BoldItalic",
];

/// The drawing operators of one page.
fn page_content(page: &[(f64, Line)]) -> String {
    let mut content = String::new();
    for (y, line) in page {
        let mut x = line.x;
        for piece in &line.pieces {
            if piece.text != " " {
                content.push_str(&format!(
                    "BT /F{} {SIZE} Tf {x:.2} {y:.2} Td {} Tj ET\n",
                    piece.face,
                    pdf_string(&piece.text)
                ));
            }
            x += piece.width;
        }
    }
    content
}

/// The objects of the file: the catalog, the page tree, the four faces, then each page and its content.
fn pdf_objects(pages: &[Vec<(f64, Line)>]) -> Vec<String> {
    let kids = (0..pages.len())
        .map(|at| format!("{} 0 R", 7 + 2 * at))
        .collect::<Vec<_>>()
        .join(" ");
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len()),
    ];
    for face in FACES {
        objects.push(format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /{face} /Encoding /WinAnsiEncoding >>"
        ));
    }
    for (at, page) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << /F0 3 0 R /F1 4 0 R /F2 5 0 R /F3 6 0 R >> >> /Contents {} 0 R >>",
            8 + 2 * at
        ));
        let content = page_content(page);
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}endstream",
            content.len()
        ));
    }
    objects
}

/// The PDF file of a part: the same paragraphs on phone-shaped pages. It holds no date and no
/// author, so the same text always gives the same bytes.
#[must_use]
pub fn pdf_output(blocks: &[OutputBlock]) -> Vec<u8> {
    let objects = pdf_objects(&pages(blocks));
    let mut bytes = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", at + 1).as_bytes());
    }
    let xref = bytes.len();
    bytes.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        bytes.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    bytes.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART: &str = "---\ntype: Branch\ntitle: Parte (II)\n---\n\n# Parte II\n\nLa marea *subía* despacio.\n<!-- note: revisar -->\n\n* * *\n<!-- scene: 7f3a -->\n\n> Nota: cambiar el nombre\n\n— ¿Vienes?\n\n<!-- scene: 91bc\nsegunda línea -->\nFin del **día**.\n";

    fn words(blocks: &[OutputBlock]) -> Vec<String> {
        blocks
            .iter()
            .map(|block| match block {
                OutputBlock::Rule => "***".to_owned(),
                OutputBlock::Paragraph(runs) => runs.iter().map(|run| run.text.as_str()).collect(),
            })
            .collect()
    }

    #[test]
    fn the_title_the_scene_markers_and_the_notes_do_not_reach_the_output() {
        let blocks = Document::parse(PART.to_owned()).output_blocks();
        assert_eq!(
            words(&blocks),
            [
                "La marea subía despacio.",
                "***",
                "— ¿Vienes?",
                "Fin del día."
            ]
        );
        let html = html_output(&blocks);
        assert!(!html.contains("<!--") && !html.contains("Parte II") && !html.contains("Nota"));
        assert!(html.contains("<p>La marea <em>subía</em> despacio.</p>"));
        assert!(html.contains("<hr>") && html.contains("<strong>día</strong>"));
    }

    #[test]
    fn an_inline_comment_leaves_the_words_around_it() {
        let source = "---\ntype: Branch\n---\nUno <!-- x --> dos.\n";
        assert_eq!(
            words(&Document::parse(source.to_owned()).output_blocks()),
            ["Uno  dos."]
        );
    }

    #[test]
    fn the_pdf_is_the_same_text_and_the_same_bytes_every_time() {
        let blocks = Document::parse(PART.to_owned()).output_blocks();
        let pdf = pdf_output(&blocks);
        assert_eq!(pdf, pdf_output(&blocks));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.starts_with("%PDF-1.4") && text.trim_end().ends_with("%%EOF"));
        assert!(text.contains("(La) Tj") && text.contains("\\277") && text.contains("\\227"));
        assert!(!text.contains("Parte") && !text.contains("scene"));
    }

    #[test]
    fn a_long_text_goes_on_several_pages() {
        let long = "palabra ".repeat(2000);
        let blocks = vec![OutputBlock::Paragraph(plain(&long))];
        let pdf = String::from_utf8_lossy(&pdf_output(&blocks)).into_owned();
        assert!(
            pdf.matches("/Type /Page ").count() > 3,
            "{}",
            pdf.matches("/Type /Page ").count()
        );
    }
}
