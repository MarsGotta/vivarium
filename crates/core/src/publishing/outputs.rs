//! The outputs of a part: an HTML file ready to paste on a website and a PDF to read on the phone,
//! both made from the same text.
//!
//! The part's title, its scene markers and its notes never reach an output. A marker or a note is
//! an HTML comment (any `<!-- … -->`, on a line of its own or inside a line), or a block quote
//! that opens with «Nota». The title is the heading that opens the text. What is left is the
//! author's prose, byte for byte in its words.

mod book;
mod chart;
mod html;
mod pdf;
mod picture;
mod sources;

use std::ops::Range;

use crate::text::block_mark::BlockMark;
use crate::text::blocks::fixed_is_prose;
use crate::text::document::{Block, BlockKind, Document};
use crate::text::inline::Run;
use crate::text::inline::publishing_runs;
use crate::text::media::{parse_gallery, parse_media_line};
use crate::text::private::{hidden, trimmed};
use crate::text::release::GoesOut;
use crate::text::rich::{Item, ListKind, Node};
use crate::text::scenes::is_starred;
use crate::text::work_blocks::WorkBlock;

pub use book::{Book, BookPart, html_book, pdf_book};
pub(crate) use html::{STARS_HTML, escape_html};
pub use html::{html_output, html_output_with};
pub use pdf::{pdf_output, pdf_output_with};
pub use picture::{PictureData, PictureKind, Pictures};
pub use sources::take_sources;
pub(crate) use sources::unsourced;

/// One piece of an output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputBlock {
    /// A paragraph of prose.
    Paragraph(Vec<Run>),
    /// A break between scenes.
    Stars,
    /// A line that divides the text.
    Rule,
    /// A heading of level 1 to 6.
    Heading {
        /// The level.
        level: u8,
        /// The heading's text.
        runs: Vec<Run>,
    },
    /// A quote: the blocks it holds.
    Quote(Vec<OutputBlock>),
    /// A list: the blocks each item holds, a paragraph first.
    List {
        /// Whether the items are numbered.
        ordered: bool,
        /// The number of the first item of a numbered list.
        start: u32,
        /// The items.
        items: Vec<Vec<OutputBlock>>,
    },
    /// A table: its header cells and its rows.
    Table {
        /// The header cells.
        header: Vec<Vec<Run>>,
        /// The body rows, each a list of cells.
        rows: Vec<Vec<Vec<Run>>>,
    },
    /// Code, as it was written.
    Code(String),
    /// A stanza of verse, its lines apart by a newline: a line too wide folds with an indent.
    Verse(Vec<Run>),
    /// A picture, by the path the text names, and what is said of it.
    Picture { path: String, alt: String },
    /// A chart or a figure, as the words of its fence.
    Chart(String),
}

/// The lines of a stanza, each with the runs it holds.
pub(crate) fn verse_lines(runs: &[Run]) -> Vec<Vec<Run>> {
    let mut lines = vec![Vec::new()];
    for run in runs {
        for (at, text) in run.text.split('\n').enumerate() {
            if at > 0 {
                lines.push(Vec::new());
            }
            let text = text.trim_end_matches('\r');
            if !text.is_empty()
                && let Some(line) = lines.last_mut()
            {
                line.push(Run {
                    text: text.to_owned(),
                    ..run.clone()
                });
            }
        }
    }
    lines
}

/// The source with every HTML comment taken out, one that spans lines included; a comment that
/// opens and never closes takes the rest of the text, as a Markdown reader reads it. A line that
/// held nothing but comments goes with its line ending, so no blank line is left where a marker
/// stood.
pub(crate) fn without_comments(source: &str) -> String {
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
    /// The block without what never goes out, or nothing when it holds none of that.
    pub(crate) fn public_text(&self, block: &Block, hidden: &[Range<usize>]) -> Option<String> {
        let span = block.span.start - self.body_start..block.span.end - self.body_start;
        trimmed(self.body(), span, hidden)
    }

    /// The pieces of this part's outputs, in order: the prose with no title, no scene marker, no
    /// note, and nothing that stays in Vivarium.
    #[must_use]
    pub fn output_blocks(&self) -> Vec<OutputBlock> {
        self.output_blocks_of(GoesOut::Text)
    }

    /// The same pieces for a species that sends out `release`.
    #[must_use]
    pub fn output_blocks_of(&self, release: GoesOut) -> Vec<OutputBlock> {
        let marks = self.block_marks();
        let hidden = hidden(self.body());
        let mut blocks = Vec::new();
        let mut opening = true;
        for block in self.blocks() {
            let mark = marks.get(block.id.as_str()).copied();
            if release.keeps(mark, self.work_block(block)) {
                continue;
            }
            let text = self.public_text(block, &hidden);
            // Read again with no marker, a row after a hard space would pass for words: it is asked here.
            if text.as_deref() != Some("") && self.opens_scene(block) {
                blocks.push(OutputBlock::Stars);
                opening = false;
                continue;
            }
            let text = text.as_deref().unwrap_or_else(|| self.text_of(block));
            // A file takes comments out of code too, inside its own block.
            let clean = Document::parse_as(without_comments(text), self.is_verse());
            for piece in clean.blocks() {
                // Taking a comment out can change what a block is, so what is written is asked too.
                if release.keeps(mark, clean.work_block(piece)) {
                    continue;
                }
                blocks.extend(drawn_pieces(&clean, piece));
                blocks.extend(piece_of(&clean, piece, mark, opening));
                opening = false;
            }
        }
        blocks
    }
}

/// The pictures or the chart a block is, when a file can hold what it shows.
fn drawn_pieces(document: &Document, block: &Block) -> Vec<OutputBlock> {
    match document.work_block(block) {
        Some(WorkBlock::Image | WorkBlock::Gallery) => pictures_of(document.text_of(block)),
        Some(WorkBlock::Chart | WorkBlock::Figure) => match document.rich_of(block) {
            Some(Node::Code { text, .. }) => vec![OutputBlock::Chart(text)],
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn pictures_of(source: &str) -> Vec<OutputBlock> {
    let lines =
        parse_gallery(source).unwrap_or_else(|| parse_media_line(source).into_iter().collect());
    lines
        .into_iter()
        .map(|line| OutputBlock::Picture {
            path: line.path,
            alt: line.text,
        })
        .collect()
}

/// What one block that goes out becomes, or nothing when a file cannot hold it.
fn piece_of(
    document: &Document,
    block: &Block,
    mark: Option<BlockMark>,
    opening: bool,
) -> Option<OutputBlock> {
    if document.work_block(block).is_some_and(WorkBlock::is_drawn) {
        return None;
    }
    let source = document.text_of(block);
    // What the author said goes out does, a note included.
    let note = mark != Some(BlockMark::GoesOut) && is_note(source);
    match document.rich_of(block) {
        _ if note => None,
        Some(Node::Heading { .. }) if opening => None,
        Some(node) => Some(from_node(&node)),
        // In a poem a line of the file is a line of the poem, indentation and all, as the editor shows it.
        None if is_stanza(document, block) => Some(OutputBlock::Verse(document.runs_of(block))),
        None => output_block(block.kind, source, opening),
    }
}

/// Whether a block is a stanza of a poem: words of the text itself, so no title and no row that divides.
fn is_stanza(document: &Document, block: &Block) -> bool {
    let text = match block.kind.as_source() {
        BlockKind::Paragraph => true,
        BlockKind::Fixed { rule } => !rule && fixed_is_prose(document.text_of(block)),
        BlockKind::Rich => false,
    };
    document.is_verse() && text
}

fn from_node(node: &Node) -> OutputBlock {
    match node {
        Node::Paragraph(text) => OutputBlock::Paragraph(text.runs.clone()),
        Node::Verse(text) => OutputBlock::Verse(text.runs.clone()),
        Node::Heading { level, text, .. } => OutputBlock::Heading {
            level: *level,
            runs: text.runs.clone(),
        },
        Node::List(list) => OutputBlock::List {
            ordered: list.kind == ListKind::Ordered,
            start: list.start,
            items: list.items.iter().map(item_blocks).collect(),
        },
        Node::Quote { content, .. } => OutputBlock::Quote(content.iter().map(from_node).collect()),
        Node::Details {
            summary, content, ..
        } => OutputBlock::Quote(
            std::iter::once(OutputBlock::Paragraph(bold(&summary.runs)))
                .chain(content.iter().map(from_node))
                .collect(),
        ),
        Node::Table(table) => OutputBlock::Table {
            header: table.header.iter().map(|cell| cell.runs.clone()).collect(),
            rows: table
                .rows
                .iter()
                .map(|row| row.iter().map(|cell| cell.runs.clone()).collect())
                .collect(),
        },
        Node::Code { text, .. } => OutputBlock::Code(text.trim_end_matches('\n').to_owned()),
    }
}

/// The line of a block that folds, which opens what it held.
fn bold(runs: &[Run]) -> Vec<Run> {
    runs.iter()
        .cloned()
        .map(|run| Run { bold: true, ..run })
        .collect()
}

/// The blocks of a list item; a task item opens with its box.
fn item_blocks(item: &Item) -> Vec<OutputBlock> {
    let mut blocks: Vec<OutputBlock> = item.content.iter().map(from_node).collect();
    if let (Some(done), Some(OutputBlock::Paragraph(runs))) = (item.checked, blocks.first_mut()) {
        runs.insert(0, Run::plain(if done { "[x] " } else { "[ ] " }));
    }
    blocks
}

/// What one block of the text becomes in an output, or nothing when it is a title or a note.
fn output_block(kind: BlockKind, source: &str, opening: bool) -> Option<OutputBlock> {
    let prose = |runs| Some(OutputBlock::Paragraph(runs));
    match kind.as_source() {
        BlockKind::Paragraph => prose(publishing_runs(source)),
        BlockKind::Fixed { rule: true } if is_starred(source) => Some(OutputBlock::Stars),
        BlockKind::Fixed { rule: true } => Some(OutputBlock::Rule),
        BlockKind::Fixed { rule: false } if fixed_is_prose(source) => {
            prose(publishing_runs(source))
        }
        BlockKind::Fixed { rule: false } if is_heading(source) => {
            (!opening).then(|| OutputBlock::Paragraph(plain(heading_text(source))))
        }
        BlockKind::Fixed { rule: false } | BlockKind::Rich => prose(plain(source)),
    }
}

fn plain(text: &str) -> Vec<Run> {
    vec![Run::plain(text)]
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART: &str = "---\ntype: Branch\ntitle: Parte (II)\n---\n\n# Parte II\n\nLa marea *subía* despacio.\n<!-- note: revisar -->\n\n* * *\n<!-- scene: 7f3a -->\n\n> Nota: cambiar el nombre\n\n— ¿Vienes?\n\n<!-- scene: 91bc\nsegunda línea -->\nFin del **día**.\n";

    fn words(blocks: &[OutputBlock]) -> Vec<String> {
        blocks
            .iter()
            .map(|block| match block {
                OutputBlock::Stars => "***".to_owned(),
                OutputBlock::Rule => "---".to_owned(),
                OutputBlock::Paragraph(runs) => runs.iter().map(|run| run.text.as_str()).collect(),
                other => format!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn a_stanza_of_a_poem_goes_out_line_by_line_with_its_indentation() {
        let body = "    Entra la *barca*  \nsin nadie\n    a la arena.\n";
        let blocks = Document::parse_as(body.to_owned(), true).output_blocks();
        let lines = match blocks.as_slice() {
            [OutputBlock::Verse(runs)] => verse_lines(runs),
            _ => Vec::new(),
        };
        let said = |line: &Vec<Run>| line.iter().map(|run| run.text.as_str()).collect::<String>();
        assert_eq!(
            lines.iter().map(said).collect::<Vec<_>>(),
            ["    Entra la barca", "sin nadie", "    a la arena."],
            "{blocks:?}"
        );
        assert!(lines.iter().flatten().any(|run| run.italic));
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
        assert!(html.contains(STARS_HTML) && html.contains("<strong>día</strong>"));
    }

    #[test]
    fn e115_a_scene_break_is_three_asterisks_in_the_copy_the_html_and_the_pdf_however_it_is_written()
     {
        for mark in [
            "***",
            "* * *",
            "***\n<!-- scene: 7f3a -->",
            "* * *\n\n<!-- scene: 7f3a -->",
            "---\n<!-- scene: 7f3a -->",
            "\u{a0}***\n<!-- scene: 7f3a -->",
            "\u{2003}* * *\n<!-- scene: 7f3a -->",
        ] {
            let source = format!("---\ntype: Branch\n---\n\nUno.\n\n{mark}\n\nDos.\n");
            let document = Document::parse(source);
            let copy = document.publishing_copy();
            assert_eq!(copy.plain, "\nUno.\n\n***\n\nDos.\n", "{mark}");
            let stars = |html: &str| (html.matches(STARS_HTML).count(), html.contains("<hr"));
            assert_eq!(stars(&copy.html), (1, false), "{mark}: {}", copy.html);
            let blocks = document.output_blocks();
            assert_eq!(words(&blocks), ["Uno.", "***", "Dos."], "{mark}");
            assert_eq!(stars(&html_output(&blocks)), (1, false), "{mark}");
            let pdf = String::from_utf8_lossy(&pdf_output(&blocks)).into_owned();
            assert_eq!(pdf.matches("(*   *   *) Tj").count(), 1, "{mark}");
        }
    }

    #[test]
    fn a_line_that_only_divides_the_text_goes_out_as_a_line() {
        let source = "---\ntype: Branch\n---\n\nUno.\n\n---\n\nDos.\n";
        let document = Document::parse(source.to_owned());
        let copy = document.publishing_copy();
        assert_eq!(copy.plain, "\nUno.\n\n---\n\nDos.\n");
        assert!(copy.html.contains("<hr>") && !copy.html.contains("***"));
        let blocks = document.output_blocks();
        assert_eq!(words(&blocks), ["Uno.", "---", "Dos."]);
        assert!(html_output(&blocks).contains("<hr>"));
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

    const RICH: &str = "---\ntype: Branch\n---\n\n# Título\n\n## Un apartado\n\nUn ~~tachado~~, `código` y [un enlace](https://example.com/a?x=1&y=2).\n\n- uno\n- dos con **negrita**\n  - anidado\n\n3. tercero\n4. cuarto\n\n<!-- vivarium: goes-out -->\n- [ ] pendiente\n- [x] hecho\n\n> Una cita\n> de dos líneas\n\n> Nota: no se publica\n\n| Nombre | Edad |\n| :----- | ---: |\n| Iris   | 30   |\n\n~~~rust\nfn main() { 1 < 2 }\n~~~\n";

    #[test]
    fn strike_code_and_links_are_formatted_in_the_html() {
        let html = html_output(&Document::parse(RICH.to_owned()).output_blocks_of(GoesOut::All));
        assert!(html.contains("<s>tachado</s>"), "{html}");
        assert!(html.contains("<code>código</code>"), "{html}");
        assert!(
            html.contains("<a href=\"https://example.com/a?x=1&amp;y=2\">un enlace</a>"),
            "{html}"
        );
    }

    #[test]
    fn a_link_that_is_not_the_web_or_a_mail_address_is_text_in_the_html() {
        let source =
            "---\ntype: Branch\n---\n\nUn [clic](javascript:alert(1)) y [otro](mailto:a@b.es).\n";
        let html = html_output(&Document::parse(source.to_owned()).output_blocks());
        assert!(
            !html.contains("javascript") || !html.contains("href=\"javascript"),
            "{html}"
        );
        assert!(
            html.contains("<a href=\"mailto:a@b.es\">otro</a>"),
            "{html}"
        );
    }

    #[test]
    fn headings_lists_quotes_tables_and_code_are_formatted_in_the_html() {
        let html = html_output(&Document::parse(RICH.to_owned()).output_blocks_of(GoesOut::All));
        assert!(
            !html.contains(">Título<"),
            "the title that opens the text stays out: {html}"
        );
        assert!(html.contains("<h2>Un apartado</h2>"), "{html}");
        assert!(html.contains("<ul>\n<li>uno</li>\n<li>dos con <strong>negrita</strong>\n<ul>\n<li>anidado</li>\n</ul>\n</li>\n</ul>"), "{html}");
        assert!(
            html.contains("<ol start=\"3\">\n<li>tercero</li>\n<li>cuarto</li>\n</ol>"),
            "{html}"
        );
        assert!(
            html.contains("<li>[ ] pendiente</li>") && html.contains("<li>[x] hecho</li>"),
            "{html}"
        );
        assert!(html.contains("<blockquote>\n<p>Una cita"), "{html}");
        assert!(
            !html.contains("Nota: no se publica"),
            "a note never reaches an output: {html}"
        );
        assert!(
            html.contains("<thead>\n<tr><th>Nombre</th><th>Edad</th></tr>\n</thead>"),
            "{html}"
        );
        assert!(html.contains("<tr><td>Iris</td><td>30</td></tr>"), "{html}");
        assert!(
            html.contains("<pre><code>fn main() { 1 &lt; 2 }</code></pre>"),
            "{html}"
        );
    }

    #[test]
    fn the_pdf_strikes_underlines_and_sets_code_in_courier_and_stays_the_same_bytes() {
        let blocks = Document::parse(RICH.to_owned()).output_blocks_of(GoesOut::All);
        let pdf = pdf_output(&blocks);
        assert_eq!(pdf, pdf_output(&blocks));
        let text = String::from_utf8_lossy(&pdf);
        assert!(
            text.contains("/BaseFont /Courier") && text.contains("/F4 "),
            "the Courier face is in the file"
        );
        assert!(
            text.contains("0.5 w") && text.contains(" l S\n"),
            "a struck or linked piece is drawn with a line"
        );
        assert!(
            text.contains("(fn) Tj") || text.contains("(fn main\\(\\) { 1 < 2 }) Tj"),
            "code is shown as it was written"
        );
        assert!(text.contains("\\225"), "the bullet of a list is drawn");
        assert!(!text.contains("Nota") && !text.contains("(T\u{ed}tulo)"));
    }

    #[test]
    fn a_link_in_the_pdf_is_clickable_across_its_words_and_never_runs_a_script() {
        let source = "---\ntype: Branch\n---\n\nVer [la página de Iris](https://example.com/a?x=1&y=2) y [esto](javascript:alert\\(1\\)) o [escribir](mailto:iris@example.com).\n";
        let pdf = pdf_output(&Document::parse(source.to_owned()).output_blocks());
        let text = String::from_utf8_lossy(&pdf);
        assert_eq!(
            text.matches("/Subtype /Link").count(),
            2,
            "one box for the three words of a link, none for the script: {text}"
        );
        assert!(
            text.contains("/URI (https://example.com/a?x=1&y=2)"),
            "{text}"
        );
        assert!(text.contains("/URI (mailto:iris@example.com)"), "{text}");
        assert!(!text.contains("javascript"), "{text}");
        assert!(text.contains("/Annots ["), "the page lists its links");
        assert_eq!(
            pdf,
            pdf_output(&Document::parse(source.to_owned()).output_blocks())
        );
    }
}
