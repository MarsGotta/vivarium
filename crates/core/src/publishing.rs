use std::collections::BTreeMap;
use std::ops::Range;

use crate::blocks::fixed_is_prose;
use crate::inline::publishing_runs;
use crate::outputs::unsourced;
use crate::private::hidden;
use crate::release::{BlockMark, GoesOut};
use crate::rich::{List, ListKind, Node, Table};
use crate::scenes::{MarkerBlock, STARS, is_starred, marker_block};
use crate::work_blocks::{WorkBlock, minutes_of};
use crate::{Block, BlockKind, Document, Run};

const PARAGRAPH: &str = "<p style=\"white-space:break-spaces\">";
/// A change of scene as words: a line drawn with `<hr>` is dropped by the sites that take a part pasted.
pub(crate) const STARS_HTML: &str = "<p style=\"text-align:center\">***</p>";

/// The two clipboard representations of a saved branch's body.
pub struct PublishingCopy {
    /// Prose with emphasis markers removed and the source's whitespace preserved.
    pub plain: String,
    /// The same prose in HTML, with bold and italic rendered.
    pub html: String,
    /// Reading time rounded to the nearest minute, at 200 words per minute.
    pub minutes: usize,
    /// The blocks that stay in Vivarium and are in neither copy: how many of each kind.
    pub left: BTreeMap<WorkBlock, usize>,
    /// Whether every one of them does go in the HTML and the PDF: what only the clipboard cannot hold.
    pub in_files: bool,
}

impl Document {
    /// Renders the body of this branch for pasting into a publishing editor. The blocks that help the
    /// author work are left out and counted.
    #[must_use]
    pub fn publishing_copy(&self) -> PublishingCopy {
        self.publishing_copy_of(GoesOut::Text)
    }

    /// The same copy for a species that sends out `release`.
    #[must_use]
    pub fn publishing_copy_of(&self, release: GoesOut) -> PublishingCopy {
        let marks = self.block_marks();
        let hidden = hidden(self.body());
        let mut copy = Copying {
            release,
            plain: String::new(),
            html: String::from("<meta charset=\"utf-8\">"),
            left: BTreeMap::new(),
            stayed: 0,
        };
        let mut previous = self.body_start;
        let mut skip_gap = false;
        for block in self.blocks() {
            if !skip_gap {
                copy.plain
                    .push_str(&self.source()[previous..block.span.start]);
            }
            previous = block.span.end;
            let mark = marks.get(block.id.as_str()).copied();
            skip_gap = !self.copy_block(block, mark, &hidden, &mut copy);
        }
        copy.plain.push_str(&self.source()[previous..]);
        PublishingCopy {
            minutes: minutes_of(&copy.plain),
            in_files: copy.stayed == 0 && !copy.left.is_empty(),
            plain: copy.plain,
            html: copy.html,
            left: copy.left,
        }
    }
}

/// The copy as it is being made.
struct Copying {
    release: GoesOut,
    plain: String,
    html: String,
    left: BTreeMap<WorkBlock, usize>,
    /// The blocks left out that the files do not hold either.
    stayed: usize,
}

impl Copying {
    /// Whether a block stays out; one that is something the author works with is counted.
    fn leaves(&mut self, mark: Option<BlockMark>, work: Option<WorkBlock>) -> bool {
        if !stays(self.release, mark, work) {
            return false;
        }
        if let Some(kind) = work {
            *self.left.entry(kind).or_default() += 1;
            self.stayed += usize::from(!goes_in_files(self.release, mark, kind));
        }
        true
    }
}

impl Document {
    /// Copies one block of the file, and says whether anything of it was.
    fn copy_block(
        &self,
        block: &Block,
        mark: Option<BlockMark>,
        hidden: &[Range<usize>],
        copy: &mut Copying,
    ) -> bool {
        if self.mark_line(block).is_some() || copy.leaves(mark, self.work_block(block)) {
            return false;
        }
        // A comment is not for who reads, however many blocks it runs across.
        let public = self.public_text(block, hidden);
        if public.as_ref().is_some_and(|text| text.is_empty()) {
            return false;
        }
        if self.opens_scene(block) {
            stars(&mut copy.plain, &mut copy.html);
            return true;
        }
        let source = self.text_of(block);
        // A scene marker is the author's bookkeeping: what is published carries none.
        let source = match marker_block(block.kind, source) {
            MarkerBlock::Alone => return false,
            MarkerBlock::WithBreak => source.lines().next().unwrap_or_default(),
            MarkerBlock::No => source,
        };
        match public {
            Some(text) => self.trimmed_copy(&text, mark, copy),
            None => {
                self.whole_copy(block, source, &mut copy.plain, &mut copy.html);
                true
            }
        }
    }

    /// A block with nothing taken out, as the file holds it.
    fn whole_copy(&self, block: &Block, source: &str, plain: &mut String, html: &mut String) {
        match self.rich_of(block) {
            Some(node) => node_copy(&unsourced(node), plain, html),
            None => block_copy(block.kind, source, plain, html),
        }
    }

    /// A block that had something taken out: what is left is read again, asked again whether it
    /// stays, since it may be another thing now, and copied as it reads. Whether anything was.
    fn trimmed_copy(&self, text: &str, mark: Option<BlockMark>, copy: &mut Copying) -> bool {
        let clean = Document::parse_as(text.to_owned(), self.is_verse());
        let mut copied = false;
        for block in clean.blocks() {
            if copy.leaves(mark, clean.work_block(block)) {
                continue;
            }
            if copied {
                copy.plain.push_str("\n\n");
            }
            copied = true;
            match clean.rich_of(block) {
                Some(node) => node_copy(&unsourced(node), &mut copy.plain, &mut copy.html),
                None => block_copy(
                    block.kind,
                    clean.text_of(block),
                    &mut copy.plain,
                    &mut copy.html,
                ),
            }
        }
        copied
    }
}

/// Whether a block is left out of the copy: what its species or its mark keeps, and, whatever
/// they say, a picture, a chart or a sound, which cannot travel in the clipboard.
fn stays(release: GoesOut, mark: Option<BlockMark>, work: Option<WorkBlock>) -> bool {
    release.keeps(mark, work) || work.is_some_and(WorkBlock::is_drawn)
}

/// Whether the HTML and the PDF hold a block the clipboard cannot.
fn goes_in_files(release: GoesOut, mark: Option<BlockMark>, kind: WorkBlock) -> bool {
    let drawn = matches!(
        kind,
        WorkBlock::Image | WorkBlock::Gallery | WorkBlock::Chart | WorkBlock::Figure
    );
    drawn && !release.keeps(mark, Some(kind))
}

fn stars(plain: &mut String, html: &mut String) {
    plain.push_str(STARS);
    html.push_str(STARS_HTML);
}

/// One block of the body, as plain text and as HTML.
fn block_copy(kind: BlockKind, source: &str, plain: &mut String, html: &mut String) {
    match kind.as_source() {
        BlockKind::Paragraph => paragraph(&publishing_runs(source), plain, html),
        BlockKind::Fixed { rule: true } if is_starred(source) => stars(plain, html),
        BlockKind::Fixed { rule: true } => {
            plain.push_str(source);
            html.push_str("<hr>");
        }
        BlockKind::Fixed { rule: false } if fixed_is_prose(source) => {
            paragraph(&publishing_runs(source), plain, html);
        }
        BlockKind::Fixed { rule: false } | BlockKind::Rich => {
            plain.push_str(source);
            html.push_str(PARAGRAPH);
            escape_html(source, html);
            html.push_str("</p>");
        }
    }
}

/// A heading, a list or a quote: its words with no Markdown in sight, and formatted in HTML. What nests
/// inside one of them goes with it.
fn node_copy(node: &Node, plain: &mut String, html: &mut String) {
    match node {
        Node::Paragraph(text) | Node::Verse(text) => paragraph(&text.runs, plain, html),
        Node::Heading { level, text, .. } => {
            html.push_str(&format!("<h{level}>"));
            marked(&text.runs, plain, html);
            html.push_str(&format!("</h{level}>"));
        }
        Node::List(list) => list_copy(list, plain, html),
        Node::Quote { content, .. } => {
            html.push_str("<blockquote>");
            nodes_copy(content, "\n\n", plain, html);
            html.push_str("</blockquote>");
        }
        Node::Details {
            summary, content, ..
        } => {
            paragraph(&summary.runs, plain, html);
            plain.push_str("\n\n");
            nodes_copy(content, "\n\n", plain, html);
        }
        Node::Table(table) => table_copy(table, plain, html),
        Node::Code { text, .. } => paragraph(&[Run::plain(text)], plain, html),
    }
}

/// A table is its cells apart by tabs as text, and a table where what is pasted into admits it.
fn table_copy(table: &Table, plain: &mut String, html: &mut String) {
    html.push_str("<table>");
    for (at, row) in std::iter::once(&table.header)
        .chain(&table.rows)
        .enumerate()
    {
        let cell = if at == 0 { "th" } else { "td" };
        if at > 0 {
            plain.push('\n');
        }
        html.push_str("<tr>");
        for (column, text) in row.iter().enumerate() {
            if column > 0 {
                plain.push('\t');
            }
            html.push_str(&format!("<{cell}>"));
            marked(&text.runs, plain, html);
            html.push_str(&format!("</{cell}>"));
        }
        html.push_str("</tr>");
    }
    html.push_str("</table>");
}

fn nodes_copy(nodes: &[Node], between: &str, plain: &mut String, html: &mut String) {
    for (at, node) in nodes.iter().enumerate() {
        if at > 0 {
            plain.push_str(between);
        }
        node_copy(node, plain, html);
    }
}

fn list_copy(list: &List, plain: &mut String, html: &mut String) {
    let ordered = list.kind == ListKind::Ordered;
    let tag = if ordered { "ol" } else { "ul" };
    if ordered && list.start != 1 {
        html.push_str(&format!("<ol start=\"{}\">", list.start));
    } else {
        html.push_str(&format!("<{tag}>"));
    }
    for (at, item) in list.items.iter().enumerate() {
        if at > 0 {
            plain.push('\n');
        }
        if ordered {
            plain.push_str(&format!("{}. ", list.start as usize + at));
        } else {
            plain.push_str("• ");
        }
        html.push_str("<li>");
        item_copy(&item.content, plain, html);
        html.push_str("</li>");
    }
    html.push_str(&format!("</{tag}>"));
}

/// What an item holds: a paragraph alone is the item itself, with no paragraph of its own.
fn item_copy(content: &[Node], plain: &mut String, html: &mut String) {
    let Some((Node::Paragraph(text), rest)) = content.split_first() else {
        nodes_copy(content, "\n", plain, html);
        return;
    };
    marked(&text.runs, plain, html);
    if !rest.is_empty() {
        plain.push('\n');
        nodes_copy(rest, "\n", plain, html);
    }
}

fn paragraph(runs: &[Run], plain: &mut String, html: &mut String) {
    html.push_str(PARAGRAPH);
    marked(runs, plain, html);
    html.push_str("</p>");
}

fn marked(runs: &[Run], plain: &mut String, html: &mut String) {
    for run in runs {
        plain.push_str(&run.text);
        let (open, close) = match (run.bold, run.italic) {
            (true, true) => ("<strong><em>", "</em></strong>"),
            (true, false) => ("<strong>", "</strong>"),
            (false, true) => ("<em>", "</em>"),
            (false, false) => ("", ""),
        };
        html.push_str(open);
        escape_html(&run.text, html);
        html.push_str(close);
    }
}

pub(crate) fn escape_html(text: &str, html: &mut String) {
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' => html.push_str("&#13;"),
            '\n' => html.push_str("<br>"),
            _ => html.push(ch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_preserves_unfixed_dialogue_emphasis_and_hard_breaks() {
        let source =
            "---\r\ntype: Branch\r\n---\r\n\r\n- *Espera*\r\n\r\n**Dos  pasos**  \r\ny uno.\r\n";
        let copy = Document::parse(source.to_owned()).publishing_copy();

        assert_eq!(copy.plain, "\r\n- Espera\r\n\r\nDos  pasos  \r\ny uno.\r\n");
        assert_eq!(
            copy.html,
            concat!(
                "<meta charset=\"utf-8\">",
                "<p style=\"white-space:break-spaces\">- <em>Espera</em></p>",
                "<p style=\"white-space:break-spaces\"><strong>Dos  pasos</strong>  <br>y uno.</p>"
            )
        );
    }

    #[test]
    fn work_blocks_stay_behind_and_are_counted() {
        let source = "—Mañana lo verás.\n\n- [x] El abrigo\n- [ ] La lonja\n\nCasi todo.\n\n![La casa](parte.assets/casa.png)\n\n- [ ] Otra\n";
        let copy = Document::parse(source.to_owned()).publishing_copy();
        assert_eq!(copy.plain, "—Mañana lo verás.\n\nCasi todo.\n\n\n");
        assert_eq!(
            copy.left.into_iter().collect::<Vec<_>>(),
            [(WorkBlock::Tasks, 2), (WorkBlock::Image, 1)]
        );
        assert!(!copy.html.contains("abrigo") && !copy.html.contains("casa"));
    }

    #[test]
    fn headings_lists_and_quotes_are_copied_with_no_markdown_in_sight() {
        let source = "## La *lonja*\n\n* uno\n* **dos**\n  * tres\n\n3. Desayuno\n4. Ferry\n\n> Subo tarde.\n>\n> Déjame caldo.\n";
        let copy = Document::parse(source.to_owned()).publishing_copy();
        assert_eq!(
            copy.plain,
            "La lonja\n\n• uno\n• dos\n• tres\n\n3. Desayuno\n4. Ferry\n\nSubo tarde.\n\nDéjame caldo.\n"
        );
        assert_eq!(
            copy.html,
            concat!(
                "<meta charset=\"utf-8\"><h2>La <em>lonja</em></h2>",
                "<ul><li>uno</li><li><strong>dos</strong><ul><li>tres</li></ul></li></ul>",
                "<ol start=\"3\"><li>Desayuno</li><li>Ferry</li></ol>",
                "<blockquote><p style=\"white-space:break-spaces\">Subo tarde.</p>",
                "<p style=\"white-space:break-spaces\">Déjame caldo.</p></blockquote>"
            )
        );
        assert!(copy.left.is_empty());
    }
}
