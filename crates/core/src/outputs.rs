//! The outputs of a part: an HTML file ready to paste on a website and a PDF to read on the phone,
//! both made from the same text.
//!
//! The part's title, its scene markers and its notes never reach an output. A marker or a note is
//! an HTML comment (any `<!-- … -->`, on a line of its own or inside a line), or a block quote
//! that opens with «Nota». The title is the heading that opens the text. What is left is the
//! author's prose, byte for byte in its words.

mod html;
mod pdf;

use crate::blocks::fixed_is_prose;
use crate::inline::publishing_runs;
use crate::rich::{Item, ListKind, Node};
use crate::work_blocks::WorkBlock;
use crate::{BlockKind, Document, Run};

pub use html::html_output;
pub use pdf::pdf_output;

/// One piece of an output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputBlock {
    /// A paragraph of prose.
    Paragraph(Vec<Run>),
    /// A break between scenes.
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
    /// The pieces of this part's outputs, in order: the prose with no title, no scene marker, no
    /// note, and none of the blocks only Vivarium draws: a picture, a chart, a view of the roots.
    #[must_use]
    pub fn output_blocks(&self) -> Vec<OutputBlock> {
        let clean = Document::parse(without_comments(self.body()));
        clean
            .blocks()
            .iter()
            .enumerate()
            .filter(|(_, block)| !clean.work_block(block).is_some_and(WorkBlock::is_drawn))
            .filter_map(|(at, block)| {
                let source = clean.text_of(block);
                match clean.rich_of(block) {
                    Some(node) => rich_block(&node, source, at == 0),
                    None => output_block(block.kind, source, at == 0),
                }
            })
            .collect()
    }
}

/// What a heading, list, quote, table or code block becomes: itself, formatted. The title that opens the text and a quote
/// that opens with «Nota» never reach an output.
fn rich_block(node: &Node, source: &str, opening: bool) -> Option<OutputBlock> {
    match node {
        Node::Heading { .. } if opening => None,
        Node::Quote { .. } if is_note(source) => None,
        _ => Some(from_node(node)),
    }
}

fn from_node(node: &Node) -> OutputBlock {
    match node {
        Node::Paragraph(text) => OutputBlock::Paragraph(text.runs.clone()),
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
        BlockKind::Fixed { rule: true } => Some(OutputBlock::Rule),
        BlockKind::Fixed { rule: false } if fixed_is_prose(source) => {
            prose(publishing_runs(source))
        }
        BlockKind::Fixed { rule: false } if is_note(source) => None,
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
                OutputBlock::Rule => "***".to_owned(),
                OutputBlock::Paragraph(runs) => runs.iter().map(|run| run.text.as_str()).collect(),
                other => format!("{other:?}"),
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
    fn a_scene_break_is_published_in_the_copy_the_html_and_the_pdf_however_it_is_written() {
        for mark in [
            "***",
            "* * *",
            "---",
            "***\n<!-- scene: 7f3a -->",
            "***\n\n<!-- scene: 7f3a -->",
        ] {
            let source = format!("---\ntype: Branch\n---\n\nUno.\n\n{mark}\n\nDos.\n");
            let document = Document::parse(source);
            let written = mark.lines().next().unwrap_or_default();
            let copy = document.publishing_copy();
            assert_eq!(copy.plain, format!("\nUno.\n\n{written}\n\nDos.\n"));
            assert_eq!(
                copy.html.matches("<hr>").count(),
                1,
                "{mark}: {}",
                copy.html
            );
            let blocks = document.output_blocks();
            assert_eq!(words(&blocks), ["Uno.", "***", "Dos."], "{mark}");
            assert_eq!(html_output(&blocks).matches("<hr>").count(), 1, "{mark}");
            let pdf = String::from_utf8_lossy(&pdf_output(&blocks)).into_owned();
            assert_eq!(pdf.matches("(*   *   *) Tj").count(), 1, "{mark}");
        }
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

    const RICH: &str = "---\ntype: Branch\n---\n\n# Título\n\n## Un apartado\n\nUn ~~tachado~~, `código` y [un enlace](https://example.com/a?x=1&y=2).\n\n- uno\n- dos con **negrita**\n  - anidado\n\n3. tercero\n4. cuarto\n\n- [ ] pendiente\n- [x] hecho\n\n> Una cita\n> de dos líneas\n\n> Nota: no se publica\n\n| Nombre | Edad |\n| :----- | ---: |\n| Iris   | 30   |\n\n~~~rust\nfn main() { 1 < 2 }\n~~~\n";

    #[test]
    fn strike_code_and_links_are_formatted_in_the_html() {
        let html = html_output(&Document::parse(RICH.to_owned()).output_blocks());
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
        let html = html_output(&Document::parse(RICH.to_owned()).output_blocks());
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
        let blocks = Document::parse(RICH.to_owned()).output_blocks();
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
