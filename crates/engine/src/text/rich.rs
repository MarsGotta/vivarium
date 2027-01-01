//! The editor's headings, lists, quotes, tables and code blocks, between the core's model of them and
//! the payload the UI shows and sends back.

use vivarium_core::{
    Align, Item, List, ListKind, Quiet, RichNode, RichText, Run as CoreRun, Table,
};

use crate::text::payload::{Block, RichAlign, RichBlock, RichItem, RichList, Run};

pub(crate) fn run(run: CoreRun) -> Run {
    Run {
        text: run.text,
        bold: run.bold,
        italic: run.italic,
        strike: run.strike,
        code: run.code,
        link: run.link,
    }
}

pub(crate) fn core_run(run: Run) -> CoreRun {
    CoreRun {
        text: run.text,
        bold: run.bold,
        italic: run.italic,
        strike: run.strike,
        code: run.code,
        link: run.link,
    }
}

fn runs(text: vivarium_core::RichText) -> Vec<Run> {
    text.runs.into_iter().map(run).collect()
}

fn text(runs: Vec<Run>) -> RichText {
    RichText::new(runs.into_iter().map(core_run).collect())
}

/// The block the UI shows for a rich block of the file.
pub(crate) fn block(id: String, node: RichNode) -> Block {
    Block::Rich {
        id,
        node: view(node),
    }
}

fn view(node: RichNode) -> RichBlock {
    match node {
        RichNode::Paragraph(text) => RichBlock::Paragraph { runs: runs(text) },
        RichNode::Verse(text) => RichBlock::Verse { runs: runs(text) },
        RichNode::Heading { level, text, .. } => RichBlock::Heading {
            level,
            runs: runs(text),
        },
        RichNode::List(list) => RichBlock::List {
            list: match list.kind {
                ListKind::Bullet => RichList::Bullet,
                ListKind::Ordered => RichList::Ordered,
                ListKind::Task => RichList::Task,
            },
            start: list.start,
            items: list
                .items
                .into_iter()
                .map(|item| RichItem {
                    checked: item.checked,
                    content: item.content.into_iter().map(view).collect(),
                })
                .collect(),
        },
        RichNode::Quote {
            notice, content, ..
        } => RichBlock::Quote {
            notice,
            content: content.into_iter().map(view).collect(),
        },
        RichNode::Details {
            summary, content, ..
        } => RichBlock::Details {
            summary: runs(summary),
            content: content.into_iter().map(view).collect(),
        },
        RichNode::Table(table) => RichBlock::Table {
            align: table.align.into_iter().map(align).collect(),
            header: table.header.into_iter().map(runs).collect(),
            rows: table
                .rows
                .into_iter()
                .map(|row| row.into_iter().map(runs).collect())
                .collect(),
        },
        RichNode::Code { info, text, .. } => RichBlock::Code { info, text },
    }
}

fn align(align: Align) -> RichAlign {
    match align {
        Align::None => RichAlign::None,
        Align::Left => RichAlign::Left,
        Align::Center => RichAlign::Center,
        Align::Right => RichAlign::Right,
    }
}

fn core_align(align: RichAlign) -> Align {
    match align {
        RichAlign::None => Align::None,
        RichAlign::Left => Align::Left,
        RichAlign::Center => Align::Center,
        RichAlign::Right => Align::Right,
    }
}

fn core_list(list: RichList, start: u32, items: Vec<RichItem>) -> List {
    List {
        kind: match list {
            RichList::Bullet => ListKind::Bullet,
            RichList::Ordered => ListKind::Ordered,
            RichList::Task => ListKind::Task,
        },
        start,
        items: items
            .into_iter()
            .map(|item| Item {
                checked: item.checked,
                content: item.content.into_iter().map(node).collect(),
                style: Quiet::default(),
            })
            .collect(),
        style: Quiet::default(),
    }
}

/// The core's block for what the editor holds.
pub(crate) fn node(block: RichBlock) -> RichNode {
    match block {
        RichBlock::Paragraph { runs } => RichNode::Paragraph(text(runs)),
        RichBlock::Verse { runs } => RichNode::Verse(text(runs)),
        RichBlock::Heading { level, runs } => RichNode::Heading {
            level: level.clamp(1, 6),
            text: text(runs),
            style: Quiet::default(),
        },
        RichBlock::List { list, start, items } => RichNode::List(core_list(list, start, items)),
        RichBlock::Quote { notice, content } => RichNode::Quote {
            notice,
            content: content.into_iter().map(node).collect(),
            style: Quiet::default(),
        },
        RichBlock::Details { summary, content } => RichNode::Details {
            summary: text(summary),
            content: content.into_iter().map(node).collect(),
            style: Quiet::default(),
        },
        RichBlock::Table {
            align,
            header,
            rows,
        } => RichNode::Table(Table {
            align: align.into_iter().map(core_align).collect(),
            header: header.into_iter().map(text).collect(),
            rows: rows
                .into_iter()
                .map(|row| row.into_iter().map(text).collect())
                .collect(),
            style: Quiet::default(),
        }),
        RichBlock::Code { info, text } => RichNode::Code {
            info,
            text,
            style: Quiet::default(),
        },
    }
}
