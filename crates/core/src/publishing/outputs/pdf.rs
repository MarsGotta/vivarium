//! The PDF file of a part: the same blocks on phone-shaped pages, set in the standard Times and Courier faces so that the
//! file embeds no font and holds no date, and the same text always gives the same bytes.

use unicode_normalization::UnicodeNormalization;

use crate::publishing::outputs::OutputBlock;
use crate::publishing::outputs::chart::Anchor::{End, Middle, Start};
use crate::publishing::outputs::chart::{Drawing, SHADES, Shape, drawing};
use crate::publishing::outputs::picture::{PictureData, Pictures};
use crate::publishing::outputs::verse_lines;
use crate::text::inline::Run;

use super::html::is_safe;

/// A phone-shaped page, 4.5 by 8 inches, in points.
const PAGE_WIDTH: f64 = 324.0;
const PAGE_HEIGHT: f64 = 576.0;
const MARGIN_X: f64 = 28.0;
const MARGIN_TOP: f64 = 36.0;
const MARGIN_BOTTOM: f64 = 36.0;
const SIZE: f64 = 12.0;
const LEADING: f64 = 17.0;
pub(super) const PARAGRAPH_GAP: f64 = 7.0;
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
const WIDTHS: [(&str, u32); 16] = [
    (" .,'", 250),
    ("acez¿?„", 444),
    ("bdhknopquvxyg0123456789«»–", 500),
    ("fr-()!¡I‘’‚‹›", 333),
    ("ijlt:;", 278),
    ("m", 778),
    ("s", 389),
    ("wœADGHKNOQUVXY", 722),
    ("CRB", 667),
    ("\"“”", 408),
    ("—…", 1000),
    ("ELTZ", 611),
    ("FPSJ", 500),
    ("MW", 900),
    ("Œ", 889),
    ("™", 980),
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
    // Bold and bold italic are the third and fourth of `FACES`.
    let bold = if matches!(face, 2 | 3) { 1.04 } else { 1.0 };
    text.chars().map(width_of).sum::<f64>() * SIZE / 1000.0 * bold
}

/// What WinAnsiEncoding adds to Latin-1, by the byte from 0x80; a space marks a byte it leaves empty.
const UPPER: &str = "€ ‚ƒ„…†‡ˆ‰Š‹Œ Ž  ‘’“”•–—˜™š›œ žŸ";

/// The byte WinAnsiEncoding gives a character, or `?` when the encoding has none.
fn win_ansi(ch: char) -> u8 {
    match ch {
        '\u{20}'..='\u{7e}' | '\u{a0}'..='\u{ff}' => ch as u32 as u8,
        _ => UPPER
            .chars()
            .zip(0x80..)
            .find(|&(upper, _)| upper == ch)
            .map_or(b'?', |(_, byte)| byte),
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
        // An accent written apart is one letter to the encoding only once composed.
        for ch in run.text.nfc() {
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

/// What a line shows instead of words: a picture or a chart, with the height it takes.
#[derive(Clone)]
enum Art {
    Picture {
        key: String,
        width: f64,
        height: f64,
    },
    Chart(Drawing),
}

impl Art {
    fn height(&self) -> f64 {
        match self {
            Art::Picture { height, .. } => *height,
            Art::Chart(drawing) => drawing.height,
        }
    }
}

/// A line of a page: where it starts, its pieces and the gap left after it.
pub(super) struct Line {
    x: f64,
    pieces: Vec<Piece>,
    gap: f64,
    art: Option<Art>,
}

impl Line {
    fn at(x: f64) -> Self {
        Line {
            x,
            pieces: Vec::new(),
            gap: 0.0,
            art: None,
        }
    }
}

/// The pages being laid out: each holds its lines with the height they stand at.
pub(super) struct Pages {
    pub(super) done: Vec<Vec<(f64, Line)>>,
    y: f64,
}

impl Pages {
    pub(super) fn new() -> Self {
        Pages {
            done: vec![Vec::new()],
            y: PAGE_HEIGHT - MARGIN_TOP,
        }
    }

    /// The page the last line stands on, counted from 0.
    pub(super) fn page(&self) -> usize {
        self.done.len() - 1
    }

    /// Puts a line on the page, on a new one when it does not fit, and leaves its gap after it.
    pub(super) fn place(&mut self, line: Line) {
        let height = line.art.as_ref().map_or(LEADING, Art::height);
        if self.y - height < MARGIN_BOTTOM && self.y < PAGE_HEIGHT - MARGIN_TOP {
            self.done.push(Vec::new());
            self.y = PAGE_HEIGHT - MARGIN_TOP;
        }
        self.y -= height;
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
pub(super) fn paragraph_lines(runs: &[Run], indent: f64, hang: f64) -> Vec<Line> {
    let mut breaker = Breaker::new(indent, hang);
    for piece in pieces(runs) {
        match piece {
            Some(piece) => breaker.push(piece),
            None => breaker.end_line(),
        }
    }
    breaker.finish()
}

/// The lines of a stanza: each verse starts at the left, as far in as the author indented it, and
/// what does not fit folds further in.
fn stanza_lines(runs: &[Run], indent: f64) -> Vec<Line> {
    let mut lines = Vec::new();
    for mut verse in verse_lines(runs) {
        let spaces = verse.first().map_or(0, |run| {
            run.text.len() - run.text.trim_start_matches(' ').len()
        });
        if let Some(first) = verse.first_mut() {
            first.text.drain(..spaces);
        }
        let start = indent + text_width(&" ".repeat(spaces), 0);
        let mut broken = paragraph_lines(&verse, start, STEP);
        if broken.is_empty() {
            broken.push(Line::at(MARGIN_X + start));
        }
        lines.extend(broken);
    }
    lines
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
        let chars: Vec<char> = row.nfc().filter(|ch| *ch != '\r').collect();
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

pub(super) fn bold_runs(runs: &[Run]) -> Vec<Run> {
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
        runs.extend(if strong {
            bold_runs(cell)
        } else {
            cell.clone()
        });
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

/// A picture as wide as the text at most, and never taller than half a page.
fn picture_lines(path: &str, alt: &str, indent: f64, pictures: &Pictures) -> Vec<Line> {
    let Some(picture) = pictures.get(path) else {
        return if alt.is_empty() {
            Vec::new()
        } else {
            paragraph_lines(&[Run::plain(alt)], indent, 0.0)
        };
    };
    let (wide, tall) = (f64::from(picture.width), f64::from(picture.height));
    let scale = ((PAGE_WIDTH - 2.0 * MARGIN_X - indent) / wide)
        .min(PAGE_HEIGHT / 2.0 / tall)
        .min(1.0);
    let mut line = Line::at(MARGIN_X + indent);
    line.art = Some(Art::Picture {
        key: path.to_owned(),
        width: wide * scale,
        height: tall * scale,
    });
    vec![line]
}

fn chart_lines(text: &str, indent: f64) -> Vec<Line> {
    let Some(drawn) = drawing(text) else {
        return code_lines(text, indent);
    };
    let mut line = Line::at(MARGIN_X);
    line.art = Some(Art::Chart(drawn));
    vec![line]
}

fn list_lines(
    ordered: bool,
    start: u32,
    items: &[Vec<OutputBlock>],
    indent: f64,
    pictures: &Pictures,
) -> Vec<Line> {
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
            item_lines.extend(block_lines(block, indent + hang, pictures));
        }
        set_last_gap(&mut item_lines, ITEM_GAP);
        lines.extend(item_lines);
    }
    lines
}

pub(super) fn set_last_gap(lines: &mut [Line], gap: f64) {
    if let Some(last) = lines.last_mut() {
        last.gap = gap;
    }
}

fn quote_lines(blocks: &[OutputBlock], indent: f64, pictures: &Pictures) -> Vec<Line> {
    let mut lines = Vec::new();
    for inner in blocks {
        let mut inner_lines = block_lines(inner, indent + STEP, pictures);
        set_last_gap(&mut inner_lines, ITEM_GAP);
        lines.extend(inner_lines);
    }
    lines
}

/// The lines of a block, stepped in by `indent`.
pub(super) fn block_lines(block: &OutputBlock, indent: f64, pictures: &Pictures) -> Vec<Line> {
    match block {
        OutputBlock::Picture { path, alt } => picture_lines(path, alt, indent, pictures),
        OutputBlock::Chart(text) => chart_lines(text, indent),
        OutputBlock::Stars | OutputBlock::Rule => vec![rule_line()],
        OutputBlock::Paragraph(runs) => paragraph_lines(runs, indent, 0.0),
        OutputBlock::Heading { runs, .. } => paragraph_lines(&bold_runs(runs), indent, 0.0),
        OutputBlock::Quote(blocks) => quote_lines(blocks, indent, pictures),
        OutputBlock::List {
            ordered,
            start,
            items,
        } => list_lines(*ordered, *start, items, indent, pictures),
        OutputBlock::Table { header, rows } => table_lines(header, rows, indent),
        OutputBlock::Code(text) => code_lines(text, indent),
        OutputBlock::Verse(runs) => stanza_lines(runs, indent),
    }
}

/// The lines of every block, cut into pages.
fn pages(blocks: &[OutputBlock], pictures: &Pictures) -> Vec<Vec<(f64, Line)>> {
    let mut pages = Pages::new();
    for block in blocks {
        let mut lines = block_lines(block, 0.0, pictures);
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

/// A page as it is drawn: its operators, the links on it and the pictures it shows.
struct Drawn {
    content: String,
    anchors: Vec<Anchor>,
    shown: Vec<String>,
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
fn page_content(page: &[(f64, Line)], images: &[&String]) -> Drawn {
    let mut drawn = Drawn {
        content: String::new(),
        anchors: Vec::new(),
        shown: Vec::new(),
    };
    for (y, line) in page {
        let mut x = line.x;
        match &line.art {
            Some(Art::Picture { key, width, height }) => {
                if let Some(at) = images.iter().position(|name| *name == key) {
                    drawn.content.push_str(&format!(
                        "q {width:.2} 0 0 {height:.2} {x:.2} {y:.2} cm /Im{at} Do Q\n"
                    ));
                    drawn.shown.push(key.clone());
                }
            }
            Some(Art::Chart(chart)) => {
                chart_content(chart, (x, y + chart.height), &mut drawn.content)
            }
            None => {}
        }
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

/// The strokes of a chart, from its top left corner on the page.
fn chart_content(chart: &Drawing, (left, top): (f64, f64), content: &mut String) {
    let outline = |points: &[(f64, f64)]| {
        let mut path = String::new();
        for (at, (x, y)) in points.iter().enumerate() {
            let step = if at == 0 { "m" } else { "l" };
            path.push_str(&format!("{:.2} {:.2} {step} ", left + x, top - y));
        }
        path
    };
    for shape in &chart.shapes {
        match shape {
            Shape::Area { points, shade } => {
                let (r, g, b) = SHADES[*shade];
                content.push_str(&format!(
                    "q {r:.2} {g:.2} {b:.2} rg {}h f Q\n",
                    outline(points)
                ));
            }
            Shape::Stroke(points) => {
                content.push_str(&format!("q 0.8 w {}S Q\n", outline(points)));
            }
            Shape::Label {
                at,
                text,
                size,
                anchor,
            } => {
                let text: String = text.nfc().collect();
                let width = text_width(&text, 0) * size / SIZE;
                let x = left + at.0
                    - match anchor {
                        Start => 0.0,
                        Middle => width / 2.0,
                        End => width,
                    };
                content.push_str(&format!(
                    "BT /F0 {size} Tf {x:.2} {:.2} Td {} Tj ET\n",
                    top - at.1,
                    pdf_string(&text)
                ));
            }
        }
    }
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

/// The objects of the file: the catalog, the page tree, the five faces, each page and its content, the
/// links and then the pictures.
fn pdf_objects(pages: &[Vec<(f64, Line)>], pictures: &Pictures) -> Vec<Vec<u8>> {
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
    let images: Vec<&String> = pictures.keys().collect();
    let drawn: Vec<Drawn> = pages
        .iter()
        .map(|page| page_content(page, &images))
        .collect();
    objects.extend(page_objects(&drawn, &images, &fonts, first_page));
    let mut objects: Vec<Vec<u8>> = objects.into_iter().map(String::into_bytes).collect();
    objects.extend(pictures.values().map(image_object));
    objects
}

/// Each page with its content, then the links of all of them. Object numbers are counted from 1.
fn page_objects(
    drawn: &[Drawn],
    images: &[&String],
    fonts: &str,
    first_page: usize,
) -> Vec<String> {
    // The links come after the last page, and the pictures after the last link.
    let mut next_link = first_page + 2 * drawn.len();
    let first_image = next_link + drawn.iter().map(|page| page.anchors.len()).sum::<usize>();
    let (mut objects, mut links) = (Vec::new(), Vec::new());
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
        let shown = page_images(page, images, first_image);
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << {fonts} >>{shown} >> /Contents {} 0 R{annots} >>",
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

/// The resources that name the pictures of a page.
fn page_images(page: &Drawn, images: &[&String], first: usize) -> String {
    let named: Vec<String> = images
        .iter()
        .enumerate()
        .filter(|(_, key)| page.shown.iter().any(|shown| shown == **key))
        .map(|(at, _)| format!("/Im{at} {} 0 R", first + at))
        .collect();
    if named.is_empty() {
        String::new()
    } else {
        format!(" /XObject << {} >>", named.join(" "))
    }
}

fn image_object(picture: &PictureData) -> Vec<u8> {
    let mut object = format!(
        "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
        picture.width,
        picture.height,
        picture.jpeg.len()
    )
    .into_bytes();
    object.extend_from_slice(&picture.jpeg);
    object.extend_from_slice(b"\nendstream");
    object
}

/// The PDF file of a part: the same blocks on phone-shaped pages. It holds no date and no
/// author, so the same text always gives the same bytes.
#[must_use]
pub fn pdf_output(blocks: &[OutputBlock]) -> Vec<u8> {
    pdf_output_with(blocks, &Pictures::new())
}

/// The same file with the pictures it names inside it.
#[must_use]
pub fn pdf_output_with(blocks: &[OutputBlock], pictures: &Pictures) -> Vec<u8> {
    file_of(&pages(blocks, pictures), pictures)
}

/// The bytes of a PDF with these pages.
pub(super) fn file_of(pages: &[Vec<(f64, Line)>], pictures: &Pictures) -> Vec<u8> {
    let objects = pdf_objects(pages, pictures);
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
mod tests {
    use super::*;

    #[test]
    fn bold_is_measured_wider_and_italic_as_roman() {
        let roman = text_width("marea", 0);
        assert_eq!(text_width("marea", 1), roman);
        assert!(text_width("marea", 2) > roman && text_width("marea", 3) > roman);
    }

    #[test]
    fn every_character_the_encoding_has_is_written_as_itself() {
        let upper = "€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ";
        let bytes: Vec<u8> = upper.chars().map(win_ansi).collect();
        let codes: Vec<u8> = (0x80..=0x9f)
            .filter(|byte| ![0x81, 0x8d, 0x8f, 0x90, 0x9d].contains(byte))
            .collect();
        assert_eq!(bytes, codes);
    }

    #[test]
    fn an_accent_written_apart_prints_as_the_same_letter() {
        let written = |said: &str| {
            let chart = format!("tipo: barras\ntitulo: {said}\ndatos:\n  {said}: 1\n");
            pdf_output(&[
                OutputBlock::Paragraph(vec![Run::plain(said)]),
                OutputBlock::Code(said.to_owned()),
                OutputBlock::Chart(chart),
            ])
        };
        let text = |said| String::from_utf8_lossy(&written(said)).into_owned();
        assert_eq!(text("cafe\u{301}"), text("caf\u{e9}"));
    }
}
