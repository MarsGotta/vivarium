use std::collections::BTreeMap;

use crate::blocks::fixed_is_prose;
use crate::inline::publishing_runs;
use crate::rich::{List, ListKind, Node};
use crate::scenes::{MarkerBlock, marker_block};
use crate::work_blocks::{WorkBlock, minutes_of};
use crate::{BlockKind, Document, Run};

const PARAGRAPH: &str = "<p style=\"white-space:break-spaces\">";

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
}

impl Document {
    /// Renders the body of this branch for pasting into a publishing editor. The blocks that help the
    /// author work are left out and counted.
    #[must_use]
    pub fn publishing_copy(&self) -> PublishingCopy {
        let mut plain = String::new();
        let mut html = String::from("<meta charset=\"utf-8\">");
        let mut left = BTreeMap::new();
        let mut previous = self.body_start;
        let mut skip_gap = false;
        for block in self.blocks() {
            if !skip_gap {
                plain.push_str(&self.source()[previous..block.span.start]);
            }
            previous = block.span.end;
            skip_gap = true;
            if let Some(kind) = self.work_block(block) {
                *left.entry(kind).or_default() += 1;
                continue;
            }
            let source = self.text_of(block);
            // A scene marker is the author's bookkeeping: what is published carries none.
            let source = match marker_block(block.kind, source) {
                MarkerBlock::Alone => continue,
                MarkerBlock::WithBreak => source.lines().next().unwrap_or_default(),
                MarkerBlock::No => source,
            };
            skip_gap = false;
            match self.rich_of(block) {
                Some(node) => node_copy(&node, &mut plain, &mut html),
                None => block_copy(block.kind, source, &mut plain, &mut html),
            }
        }
        plain.push_str(&self.source()[previous..]);
        let minutes = minutes_of(&plain);
        PublishingCopy {
            plain,
            html,
            minutes,
            left,
        }
    }
}

/// One block of the body, as plain text and as HTML.
fn block_copy(kind: BlockKind, source: &str, plain: &mut String, html: &mut String) {
    match kind.as_source() {
        BlockKind::Paragraph => paragraph(&publishing_runs(source), plain, html),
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
        Node::Paragraph(text) => paragraph(&text.runs, plain, html),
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
        Node::Table(table) => {
            for row in std::iter::once(&table.header).chain(&table.rows) {
                let words: Vec<String> = row.iter().map(|cell| words_of(&cell.runs)).collect();
                paragraph(&[Run::plain(&words.join("\t"))], plain, html);
                plain.push('\n');
            }
        }
        Node::Code { text, .. } => paragraph(&[Run::plain(text)], plain, html),
    }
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

fn words_of(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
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
