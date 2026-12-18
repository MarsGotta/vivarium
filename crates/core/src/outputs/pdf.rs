//! The PDF file of a part: the same blocks on phone-shaped pages, set in the standard Times and Courier faces so that the
//! file embeds no font and holds no date, and the same text always gives the same bytes.

use unicode_normalization::UnicodeNormalization;

use crate::{OutputBlock, Run};

use super::html::is_safe;

/// A phone-shaped page, 4.5 by 8 inches, in points.
const PAGE_WIDTH: f64 = 324.0;
const PAGE_HEIGHT: f64 = 576.0;
const MARGIN_X: f64 = 28.0;
const MARGIN_TOP: f64 = 36.0;
const MARGIN_BOTTOM: f64 = 36.0;
const SIZE: f64 = 12.0;
const LEADING: f64 = 17.0;
const PARAGRAPH_GAP: f64 = 7.0;
/// The gap between the items of a list and the blocks of a quote.
const ITEM_GAP: f64 = 2.0;
/// How far a quote or a nested list steps in.
const STEP: f64 = 16.0;
/// The face of code: Courier.
const CODE_FACE: usize = 4;

/// One word or space of a line, in a face.
struct Piece {
    text: String,
    face: usize,
    width: f64,
    strike: bool,
    underline: bool,
    /// Where a click on it goes, when it is the text of a link that goes where a reader expects.
    link: Option<String>,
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
    if face == CODE_FACE {
        return text.chars().count() as f64 * 0.6 * SIZE;
    }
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

fn piece(text: String, run: &Run, face: usize) -> Piece {
    Piece {
        width: text_width(&text, face),
        text,
        face,
        strike: run.strike,
        underline: run.link.is_some(),
        link: run
            .link
            .as_deref()
            .filter(|url| is_safe(url))
            .map(str::to_owned),
    }
}

/// The pieces of a paragraph: words and spaces in their faces, with a line break where the text has one.
fn pieces(runs: &[Run]) -> Vec<Option<Piece>> {
    let mut out = Vec::new();
    for run in runs {
        let face = if run.code {
            CODE_FACE
        } else {
            usize::from(run.italic) + 2 * usize::from(run.bold)
        };
        let mut word = String::new();
        let flush = |word: &mut String, out: &mut Vec<Option<Piece>>| {
            if !word.is_empty() {
                out.push(Some(piece(std::mem::take(word), run, face)));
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
                    out.push(Some(piece(" ".to_owned(), run, face)));
                }
                ch => word.push(ch),
            }
        }
        flush(&mut word, &mut out);
    }
    out
}

/// A line of a page: where it starts, its pieces and the gap left after it.
struct Line {
    x: f64,
    pieces: Vec<Piece>,
    gap: f64,
}

impl Line {
    fn at(x: f64) -> Self {
        Line {
            x,
            pieces: Vec::new(),
            gap: 0.0,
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

    /// Puts a line on the page, on a new one when it does not fit, and leaves its gap after it.
    fn place(&mut self, line: Line) {
        if self.y - LEADING < MARGIN_BOTTOM {
            self.done.push(Vec::new());
            self.y = PAGE_HEIGHT - MARGIN_TOP;
        }
        self.y -= LEADING;
        let gap = line.gap;
        if let Some(page) = self.done.last_mut() {
            page.push((self.y, line));
        }
        self.y -= gap;
    }
}

/// Breaks a paragraph into lines at the page's width: the first line starts at `indent`, the next ones `hang` further in.
struct Breaker {
    lines: Vec<Line>,
    current: Line,
    used: f64,
    indent: f64,
    hang: f64,
}

impl Breaker {
    fn new(indent: f64, hang: f64) -> Self {
        Breaker {
            lines: Vec::new(),
            current: Line::at(MARGIN_X + indent),
            used: 0.0,
            indent,
            hang,
        }
    }

    fn room(&self) -> f64 {
        let hang = if self.lines.is_empty() {
            0.0
        } else {
            self.hang
        };
        PAGE_WIDTH - 2.0 * MARGIN_X - self.indent - hang
    }

    fn end_line(&mut self) {
        let next = Line::at(MARGIN_X + self.indent + self.hang);
        self.lines.push(std::mem::replace(&mut self.current, next));
        self.used = 0.0;
    }

    fn push(&mut self, piece: Piece) {
        let is_space = piece.text == " ";
        let wrap = self.used + piece.width > self.room() && !self.current.pieces.is_empty();
        if wrap && !is_space {
            while self
                .current
                .pieces
                .last()
                .is_some_and(|last| last.text == " ")
            {
                self.current.pieces.pop();
            }
            self.end_line();
        }
        if is_space && self.current.pieces.is_empty() {
            return;
        }
        self.used += piece.width;
        self.current.pieces.push(piece);
    }

    fn finish(mut self) -> Vec<Line> {
        if !self.current.pieces.is_empty() {
            self.lines.push(self.current);
        }
        self.lines
    }
}

/// The lines of a paragraph, broken at the page's width and wherever the text breaks a line.
fn paragraph_lines(runs: &[Run], indent: f64, hang: f64) -> Vec<Line> {
    let mut breaker = Breaker::new(indent, hang);
    for piece in pieces(runs) {
        match piece {
            Some(piece) => breaker.push(piece),
            None => breaker.end_line(),
        }
    }
    breaker.finish()
}

/// The line that stands for a break between scenes, centred.
fn rule_line() -> Line {
    let text = "*   *   *".to_owned();
    let width = text_width(&text, 0);
    let mut line = Line::at((PAGE_WIDTH - width) / 2.0);
    line.pieces.push(Piece {
        text,
        face: 0,
        width,
        strike: false,
        underline: false,
        link: None,
    });
    line
}

/// The lines of a code block: one per line of the code, cut where a line is wider than the page.
fn code_lines(text: &str, indent: f64) -> Vec<Line> {
    let per_line = (((PAGE_WIDTH - 2.0 * MARGIN_X - indent) / (0.6 * SIZE)) as usize).max(1);
    let mut lines = Vec::new();
    for row in text.split('\n') {
        let chars: Vec<char> = row.chars().filter(|ch| *ch != '\r').collect();
        for chunk in chars
            .chunks(per_line)
            .chain(chars.is_empty().then_some(&[][..]))
        {
            let text: String = chunk.iter().collect();
            let mut line = Line::at(MARGIN_X + indent);
            line.pieces.push(Piece {
                width: text_width(&text, CODE_FACE),
                text,
                face: CODE_FACE,
                strike: false,
                underline: false,
                link: None,
            });
            lines.push(line);
        }
    }
    lines
}

fn bold(runs: &[Run]) -> Vec<Run> {
    runs.iter()
        .map(|run| Run {
            bold: true,
            ..run.clone()
        })
        .collect()
}

/// The cells of a table row on one line, apart by a bar.
fn row_runs(cells: &[Vec<Run>], strong: bool) -> Vec<Run> {
    let mut runs = Vec::new();
    for (at, cell) in cells.iter().enumerate() {
        if at > 0 {
            runs.push(Run::plain("  |  "));
        }
        runs.extend(if strong { bold(cell) } else { cell.clone() });
    }
    runs
}

fn table_lines(header: &[Vec<Run>], rows: &[Vec<Vec<Run>>], indent: f64) -> Vec<Line> {
    let mut lines = paragraph_lines(&row_runs(header, true), indent, 0.0);
    for row in rows {
        lines.extend(paragraph_lines(&row_runs(row, false), indent, 0.0));
    }
    lines
}

fn list_lines(ordered: bool, start: u32, items: &[Vec<OutputBlock>], indent: f64) -> Vec<Line> {
    let mut lines = Vec::new();
    for (at, item) in items.iter().enumerate() {
        let marker = if ordered {
            format!("{}. ", u64::from(start) + at as u64)
        } else {
            "• ".to_owned()
        };
        let hang = text_width(&marker, 0);
        let (first, rest) = match item.split_first() {
            Some((OutputBlock::Paragraph(runs), rest)) => (runs.clone(), rest),
            _ => (Vec::new(), item.as_slice()),
        };
        let mut runs = vec![Run::plain(&marker)];
        runs.extend(first);
        let mut item_lines = paragraph_lines(&runs, indent, hang);
        for block in rest {
            item_lines.extend(block_lines(block, indent + hang));
        }
        set_last_gap(&mut item_lines, ITEM_GAP);
        lines.extend(item_lines);
    }
    lines
}

fn set_last_gap(lines: &mut [Line], gap: f64) {
    if let Some(last) = lines.last_mut() {
        last.gap = gap;
    }
}

/// The lines of a block, stepped in by `indent`.
fn block_lines(block: &OutputBlock, indent: f64) -> Vec<Line> {
    match block {
        OutputBlock::Rule => vec![rule_line()],
        OutputBlock::Paragraph(runs) => paragraph_lines(runs, indent, 0.0),
        OutputBlock::Heading { runs, .. } => paragraph_lines(&bold(runs), indent, 0.0),
        OutputBlock::Quote(blocks) => {
            let mut lines = Vec::new();
            for inner in blocks {
                let mut inner_lines = block_lines(inner, indent + STEP);
                set_last_gap(&mut inner_lines, ITEM_GAP);
                lines.extend(inner_lines);
            }
            lines
        }
        OutputBlock::List {
            ordered,
            start,
            items,
        } => list_lines(*ordered, *start, items, indent),
        OutputBlock::Table { header, rows } => table_lines(header, rows, indent),
        OutputBlock::Code(text) => code_lines(text, indent),
    }
}

/// The lines of every block, cut into pages.
fn pages(blocks: &[OutputBlock]) -> Vec<Vec<(f64, Line)>> {
    let mut pages = Pages::new();
    for block in blocks {
        let mut lines = block_lines(block, 0.0);
        set_last_gap(&mut lines, PARAGRAPH_GAP);
        for line in lines {
            pages.place(line);
        }
    }
    pages.done
}

const FACES: [&str; 5] = [
    "Times-Roman",
    "Times-Italic",
    "Times-Bold",
    "Times-BoldItalic",
    "Courier",
];

/// The stroke that strikes through or underlines a piece.
fn decoration(x: f64, y: f64, width: f64) -> String {
    format!("0.5 w {x:.2} {y:.2} m {:.2} {y:.2} l S\n", x + width)
}

/// Where a click goes: a box on the page and the address it opens.
struct Anchor {
    rect: [f64; 4],
    url: String,
}

/// A page as it is drawn: its operators and the links on it.
struct Drawn {
    content: String,
    anchors: Vec<Anchor>,
}

/// Adds the box of a linked piece to the anchors, joined to the one before it when the same link goes on across it.
fn anchor(anchors: &mut Vec<Anchor>, (x, y): (f64, f64), piece: &Piece) {
    let Some(url) = &piece.link else {
        return;
    };
    let (bottom, top) = (y - 3.0, y + SIZE);
    if let Some(last) = anchors.last_mut()
        && last.url == *url
        && (last.rect[2] - x).abs() < 0.001
        && (last.rect[1] - bottom).abs() < 0.001
    {
        last.rect[2] = x + piece.width;
        return;
    }
    anchors.push(Anchor {
        rect: [x, bottom, x + piece.width, top],
        url: url.clone(),
    });
}

/// The drawing operators of one page, and where its links are.
fn page_content(page: &[(f64, Line)]) -> Drawn {
    let mut drawn = Drawn {
        content: String::new(),
        anchors: Vec::new(),
    };
    for (y, line) in page {
        let mut x = line.x;
        for piece in &line.pieces {
            if piece.text != " " {
                drawn.content.push_str(&format!(
                    "BT /F{} {SIZE} Tf {x:.2} {y:.2} Td {} Tj ET\n",
                    piece.face,
                    pdf_string(&piece.text)
                ));
            }
            if piece.strike {
                drawn
                    .content
                    .push_str(&decoration(x, y + SIZE * 0.3, piece.width));
            }
            if piece.underline {
                drawn.content.push_str(&decoration(x, y - 1.5, piece.width));
            }
            anchor(&mut drawn.anchors, (x, *y), piece);
            x += piece.width;
        }
    }
    drawn
}

/// A PDF string of an address: plain ASCII as it is, every other byte and the characters a reader could trip on as `%XX`.
fn uri_string(url: &str) -> String {
    let mut out = String::from("(");
    for byte in url.trim().bytes() {
        match byte {
            b'(' | b')' | b'\\' | 0..=0x20 | 0x7f..=0xff => out.push_str(&format!("%{byte:02X}")),
            _ => out.push(char::from(byte)),
        }
    }
    out.push(')');
    out
}

/// The annotation that makes a box a link.
fn link_object(anchor: &Anchor) -> String {
    let [left, bottom, right, top] = anchor.rect;
    format!(
        "<< /Type /Annot /Subtype /Link /Rect [{left:.2} {bottom:.2} {right:.2} {top:.2}] /Border [0 0 0] /A << /S /URI /URI {} >> >>",
        uri_string(&anchor.url)
    )
}

/// The objects of the file: the catalog, the page tree, the five faces, each page and its content, then the links.
fn pdf_objects(pages: &[Vec<(f64, Line)>]) -> Vec<String> {
    let first_page = 3 + FACES.len();
    let kids = (0..pages.len())
        .map(|at| format!("{} 0 R", first_page + 2 * at))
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
    let fonts = (0..FACES.len())
        .map(|face| format!("/F{face} {} 0 R", 3 + face))
        .collect::<Vec<_>>()
        .join(" ");
    let drawn: Vec<Drawn> = pages.iter().map(|page| page_content(page)).collect();
    // The links come after the last page: object numbers are counted from 1.
    let mut next_link = first_page + 2 * pages.len();
    let mut links = Vec::new();
    for (at, page) in drawn.iter().enumerate() {
        let ids = page
            .anchors
            .iter()
            .map(|anchor| {
                links.push(link_object(anchor));
                next_link += 1;
                format!("{} 0 R", next_link - 1)
            })
            .collect::<Vec<_>>();
        let annots = if ids.is_empty() {
            String::new()
        } else {
            format!(" /Annots [{}]", ids.join(" "))
        };
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << {fonts} >> >> /Contents {} 0 R{annots} >>",
            first_page + 1 + 2 * at
        ));
        let content = &page.content;
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}endstream",
            content.len()
        ));
    }
    objects.extend(links);
    objects
}

/// The PDF file of a part: the same blocks on phone-shaped pages. It holds no date and no
/// author, so the same text always gives the same bytes.
#[must_use]
pub fn pdf_output(blocks: &[OutputBlock]) -> Vec<u8> {
    pdf_output_with_cover(blocks, None)
}

/// The matrix that stands a picture upright in the box `width` by `height` at (`x`, `y`), as the EXIF orientation says it is stored.
fn upright(orientation: u8, (width, height): (f64, f64), (x, y): (f64, f64)) -> String {
    let [a, b, c, d, e, f] = match orientation {
        2 => [-width, 0.0, 0.0, height, x + width, y],
        3 => [-width, 0.0, 0.0, -height, x + width, y + height],
        4 => [width, 0.0, 0.0, -height, x, y + height],
        5 => [0.0, height, width, 0.0, x, y],
        6 => [0.0, -height, width, 0.0, x, y + height],
        7 => [0.0, -height, -width, 0.0, x + width, y + height],
        8 => [0.0, height, -width, 0.0, x + width, y],
        _ => [width, 0.0, 0.0, height, x, y],
    };
    format!("{a:.2} {b:.2} {c:.2} {d:.2} {e:.2} {f:.2} cm")
}

/// The cover page: the picture as wide as the page's margins allow, from the top margin down, turned upright.
fn cover_page(image: &super::cover::PdfImage, content: usize, picture: usize) -> (String, String) {
    let (stored_width, stored_height) = if image.orientation >= 5 {
        (f64::from(image.height), f64::from(image.width))
    } else {
        (f64::from(image.width), f64::from(image.height))
    };
    let width = PAGE_WIDTH - 2.0 * MARGIN_X;
    let height =
        (width * stored_height / stored_width).min(PAGE_HEIGHT - MARGIN_TOP - MARGIN_BOTTOM);
    let width = height * stored_width / stored_height;
    let x = (PAGE_WIDTH - width) / 2.0;
    let y = PAGE_HEIGHT - MARGIN_TOP - height;
    let draw = format!(
        "q {} /Im0 Do Q\n",
        upright(image.orientation, (width, height), (x, y))
    );
    (
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /XObject << /Im0 {picture} 0 R >> >> /Contents {content} 0 R >>"
        ),
        format!("<< /Length {} >>\nstream\n{draw}endstream", draw.len()),
    )
}

/// Adds the cover page, its content and the picture after the other objects, and puts the page first in the page tree.
fn add_cover(objects: &mut Vec<Vec<u8>>, image: &super::cover::PdfImage) {
    let n = objects.len();
    let (page, content) = cover_page(image, n + 2, n + 3);
    let tree = String::from_utf8_lossy(&objects[1]).into_owned();
    let tree = tree.replacen("/Kids [", &format!("/Kids [{} 0 R ", n + 1), 1);
    let count = tree
        .rsplit("/Count ")
        .next()
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|c| c.parse::<usize>().ok())
        .unwrap_or(0);
    objects[1] = tree
        .replace(&format!("/Count {count}"), &format!("/Count {}", count + 1))
        .into_bytes();
    objects.push(page.into_bytes());
    objects.push(content.into_bytes());
    let parms = image
        .parms
        .as_ref()
        .map_or_else(String::new, |parms| format!(" /DecodeParms {parms}"));
    let mut picture = format!(
        "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /{} /BitsPerComponent 8 /Filter /{}{parms} /Length {} >>\nstream\n",
        image.width,
        image.height,
        image.space,
        image.filter,
        image.data.len()
    )
    .into_bytes();
    picture.extend_from_slice(&image.data);
    picture.extend_from_slice(b"\nendstream");
    objects.push(picture);
}

/// The PDF file of a part with its header image on a first page of its own, when the picture's format can be put in a PDF as it is.
#[must_use]
pub fn pdf_output_with_cover(blocks: &[OutputBlock], cover: Option<&super::CoverImage>) -> Vec<u8> {
    let mut objects: Vec<Vec<u8>> = pdf_objects(&pages(blocks))
        .into_iter()
        .map(String::into_bytes)
        .collect();
    if let Some(image) = cover.and_then(super::cover::pdf_image) {
        add_cover(&mut objects, &image);
    }
    let mut bytes = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n", at + 1).as_bytes());
        bytes.extend_from_slice(object);
        bytes.extend_from_slice(b"\nendobj\n");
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
mod cover_tests {
    use super::*;

    /// engine bug review 4: the cover of a sideways portrait is drawn turned, in a box as tall as the picture is when upright.
    #[test]
    fn a_sideways_picture_is_drawn_turned_upright() {
        assert_eq!(
            upright(1, (100.0, 50.0), (10.0, 20.0)),
            "100.00 0.00 0.00 50.00 10.00 20.00 cm"
        );
        assert_eq!(
            upright(6, (100.0, 50.0), (10.0, 20.0)),
            "0.00 -50.00 100.00 0.00 10.00 70.00 cm"
        );
    }
}
