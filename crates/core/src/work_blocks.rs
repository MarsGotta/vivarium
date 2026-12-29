//! The blocks that help the author work and are not published: a list of tasks, a table, a chart, a
//! picture… They stay in Vivarium: the copy for publishing leaves them out and says so, and reading aloud,
//! the reading time and the craft of the prose pass over them. One rule, read from the Markdown alone.

use crate::blocks::is_definition;
use crate::inline::publishing_runs;
use crate::media::{MediaKind, parse_gallery, parse_media_line};
use crate::rich::{ListKind, Node};
use crate::{Block, BlockKind, Document};

/// What a block that is not published is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkBlock {
    /// A list of tasks.
    Tasks,
    /// A block that folds.
    Fold,
    /// A notice.
    Notice,
    /// A table.
    Table,
    /// A picture.
    Image,
    /// Several pictures in a row.
    Gallery,
    /// A film.
    Video,
    /// A sound.
    Audio,
    /// A link to a file beside the document.
    File,
    /// A link that stands alone on its line.
    Link,
    /// A link to another branch or document that stands alone on its line.
    Reference,
    /// Code.
    Code,
    /// A view of the work's roots.
    View,
    /// A chart.
    Chart,
    /// One figure with its words.
    Figure,
    /// A diagram.
    Diagram,
    /// A form the author fills in.
    Form,
}

impl WorkBlock {
    /// Whether a file made from the text cannot hold the block: what it shows is not in its words.
    #[must_use]
    pub fn is_drawn(self) -> bool {
        !matches!(
            self,
            Self::Tasks
                | Self::Fold
                | Self::Notice
                | Self::Table
                | Self::Code
                | Self::File
                | Self::Link
                | Self::Reference
        )
    }
}

/// The first word after the fence of the blocks that hold data, and what each one is.
const FENCES: [(&str, WorkBlock); 4] = [
    ("vista", WorkBlock::View),
    ("grafica", WorkBlock::Chart),
    ("mermaid", WorkBlock::Diagram),
    ("ficha", WorkBlock::Form),
];

impl Document {
    /// What `block` is when it is not published, or none when it is part of the text.
    #[must_use]
    pub fn work_block(&self, block: &Block) -> Option<WorkBlock> {
        match block.kind {
            BlockKind::Paragraph => of_line(self.text_of(block)),
            BlockKind::Rich => self.rich_of(block).as_ref().and_then(of_node),
            _ => None,
        }
    }
}

/// Reading time rounded to the nearest minute, at 200 words per minute; never under one.
pub(crate) fn minutes_of(text: &str) -> usize {
    let words = text
        .split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count();
    ((words + 100) / 200).max(1)
}

fn of_node(node: &Node) -> Option<WorkBlock> {
    match node {
        Node::List(list) if list.kind == ListKind::Task => Some(WorkBlock::Tasks),
        Node::Quote {
            notice: Some(_), ..
        } => Some(WorkBlock::Notice),
        Node::Details { .. } => Some(WorkBlock::Fold),
        Node::Table(_) => Some(WorkBlock::Table),
        Node::Code { info, text, .. } => Some(of_fence(info, text)),
        Node::Paragraph(_)
        | Node::Verse(_)
        | Node::Heading { .. }
        | Node::List(_)
        | Node::Quote { .. } => None,
    }
}

/// What a fenced block holds, by the word after its fence. A chart of one figure is a figure.
fn of_fence(info: &str, text: &str) -> WorkBlock {
    let word = info.split_whitespace().next().unwrap_or_default();
    let kind = FENCES
        .iter()
        .find_map(|(name, kind)| (*name == word).then_some(*kind))
        .unwrap_or(WorkBlock::Code);
    let figure = |line: &str| {
        line.split_once(':')
            .is_some_and(|(key, value)| key.trim() == "tipo" && value.trim() == "cifra")
    };
    if kind == WorkBlock::Chart && text.lines().any(figure) {
        return WorkBlock::Figure;
    }
    kind
}

/// What a paragraph is when a picture, a sound, a film or a link is all it holds.
fn of_line(source: &str) -> Option<WorkBlock> {
    if parse_gallery(source).is_some() {
        return Some(WorkBlock::Gallery);
    }
    if let Some(line) = parse_media_line(source) {
        return Some(match line.kind {
            MediaKind::Image => WorkBlock::Image,
            MediaKind::Audio => WorkBlock::Audio,
            MediaKind::Video => WorkBlock::Video,
        });
    }
    if !source.starts_with('[') || is_definition(source) {
        return None;
    }
    let runs = publishing_runs(source);
    let link = runs.first()?.link.clone()?;
    let alone = runs.iter().all(|run| run.link.as_deref() == Some(&*link));
    alone.then(|| of_link(&link))
}

fn of_link(target: &str) -> WorkBlock {
    let path = target.split(['#', '?']).next().unwrap_or_default();
    if target.contains("://") || target.starts_with("mailto:") {
        WorkBlock::Link
    } else if path.is_empty() || path.ends_with(".md") {
        WorkBlock::Reference
    } else {
        WorkBlock::File
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<Option<WorkBlock>> {
        let document = Document::parse(source.to_owned());
        document
            .blocks()
            .iter()
            .map(|block| document.work_block(block))
            .collect()
    }

    #[test]
    fn what_is_published_is_no_work_block() {
        let source = "Iris miró [la carta](https://ejemplo.org) y calló.\n\n—No.\n\n# Uno\n\n* a\n* b\n\n1. a\n\n> Subo tarde.\n\n***\n\n---\n";
        assert!(kinds(source).iter().all(Option::is_none));
    }

    #[test]
    fn each_block_that_stays_says_what_it_is() {
        let cases = [
            ("- [ ] El abrigo\n- [x] La lonja\n", WorkBlock::Tasks),
            ("> [!NOTE]\n> La lonja cierra.\n", WorkBlock::Notice),
            (
                "<details>\n<summary>La regata</summary>\n\nMartes.\n\n</details>\n",
                WorkBlock::Fold,
            ),
            (
                "| Día | Hora |\n| --- | --- |\n| Lunes | 11 |\n",
                WorkBlock::Table,
            ),
            ("![La casa](parte.assets/casa.png)\n", WorkBlock::Image),
            (
                "![A](p.assets/a.png)\n![B](p.assets/b.png)\n",
                WorkBlock::Gallery,
            ),
            ("[La campana](parte.assets/campana.m4a)\n", WorkBlock::Audio),
            ("[El muelle](parte.assets/muelle.mp4)\n", WorkBlock::Video),
            ("[plano.pdf](parte.assets/plano.pdf)\n", WorkBlock::File),
            (
                "[El tiempo en la ría](https://ejemplo.org/ria)\n",
                WorkBlock::Link,
            ),
            ("[8 (II)](../cap-08/parte-2.md)\n", WorkBlock::Reference),
            ("```\nlet a = 1;\n```\n", WorkBlock::Code),
            (
                "```vista\nraices: secretos\nforma: tabla\n```\n",
                WorkBlock::View,
            ),
            (
                "```grafica\ntipo: barras\ndatos:\n  Nora: 41\n```\n",
                WorkBlock::Chart,
            ),
            (
                "```grafica\ntipo: cifra\nvalor: 17\n```\n",
                WorkBlock::Figure,
            ),
            ("```mermaid\ngraph LR\n  A --> B\n```\n", WorkBlock::Diagram),
            (
                "```ficha\nQué quiere: Subir al faro\n```\n",
                WorkBlock::Form,
            ),
        ];
        for (source, expected) in cases {
            assert_eq!(kinds(source), [Some(expected)], "{source}");
        }
    }
}
