//! The outline and the tree as they stand, read once for a change: which paragraph says what about which branch, and
//! what each branch is called there.

use std::collections::BTreeMap;
use std::path::Path;

use vivarium_core::{
    Document, Kit, MentionNames, OutlineNode, OutlineText, Shape, ViewBlock, ViewWords,
    outline_text, view_blocks,
};

use super::stations::{Tree, code};
use crate::kit::OutlineConfig;
use crate::store::Directory;
use crate::tree::Node;

/// What a change reads before it writes.
pub(crate) struct Snapshot {
    tree: Tree,
    pub(crate) known: Vec<OutlineNode>,
    pub(crate) blocks: Vec<ViewBlock>,
    pub(crate) text: OutlineText,
    stations: Vec<usize>,
    eve: Option<String>,
}

/// What a snapshot is read with.
pub(crate) struct SnapshotInput<'a> {
    pub(crate) work: &'a Path,
    pub(crate) dir: &'a Directory,
    pub(crate) kit: &'a Kit,
    pub(crate) config: &'a OutlineConfig,
    pub(crate) words: &'a ViewWords,
    pub(crate) names: &'a MentionNames,
}

impl Snapshot {
    pub(crate) fn take(input: &SnapshotInput<'_>, source: &str) -> Self {
        let tree = Tree::read(input.work, input.dir, input.kit);
        let known = super::text::known(&tree);
        let document = Document::parse(source.to_owned());
        let blocks = view_blocks(&document, input.words, input.names);
        let text = outline_text(
            &document,
            &blocks,
            input.words,
            input.names,
            &known,
            &input.config.rules,
        );
        let stations = tree.stations(input.config);
        Self {
            tree,
            known,
            blocks,
            text,
            stations,
            eve: input.config.eve.clone(),
        }
    }

    pub(crate) fn nodes(&self) -> &[Node] {
        &self.tree.nodes
    }

    /// The words of block `index`.
    pub(crate) fn text_of(&self, index: usize) -> Option<String> {
        let block = self.blocks.iter().find(|block| block.index == index)?;
        Some(block.text.clone())
    }

    pub(crate) fn at(&self, id: &str) -> Option<usize> {
        self.tree.nodes.iter().position(|node| node.id == id)
    }

    pub(crate) fn is_unit(&self, at: usize) -> bool {
        self.tree.unit[at]
    }

    pub(crate) fn is_eve(&self, at: usize) -> bool {
        Some(&self.tree.nodes[at].level.id) == self.eve.as_ref()
    }

    /// The station that holds a branch, or the branch itself when it is one.
    pub(crate) fn station_of(&self, at: usize) -> Option<usize> {
        let index = self.tree.station_of(at, &self.stations)?;
        self.stations.get(index).copied()
    }

    /// What the outline calls a branch: «Episodio 4», «8 (III)», «Víspera», or a title between quotes.
    pub(crate) fn code(&self, at: usize) -> String {
        let node = &self.tree.nodes[at];
        if self.stations.contains(&at) {
            return match (node.number, node.title.as_deref()) {
                (Some(number), _) => node.level.label_for(number),
                (None, Some(title)) => format!("«{title}»"),
                (None, None) => node.label.clone(),
            };
        }
        if self.is_eve(at) {
            return node.level.label.clone();
        }
        code(&self.tree, at, node.parent)
    }

    /// The line about a unit: its paragraph and the lead as written.
    pub(crate) fn line(&self, at: usize) -> Option<(usize, &str)> {
        self.text
            .lines
            .iter()
            .find(|line| line.target == at)
            .map(|line| (line.index, line.lead.as_str()))
    }

    /// The heading of a station's section.
    pub(crate) fn heading(&self, station: usize) -> Option<usize> {
        self.blocks
            .iter()
            .zip(&self.text.section_of)
            .find(|(block, section)| {
                matches!(block.shape, Shape::Heading(_)) && **section == Some(station)
            })
            .map(|(block, _)| block.index)
    }

    pub(crate) fn summary(&self, station: usize) -> Option<usize> {
        let found = self
            .text
            .summaries
            .iter()
            .find(|said| said.target == station)?;
        Some(found.index)
    }

    pub(crate) fn when(&self, station: usize) -> Option<usize> {
        let found = self.text.whens.iter().find(|said| said.target == station)?;
        Some(found.index)
    }

    /// Where a line about `at` goes: after the line of the unit before it in its station, else after what the station's
    /// section opens with. None when the station has no section.
    pub(crate) fn anchor(&self, at: usize) -> Option<usize> {
        let station = self.station_of(at)?;
        let before = (station..at)
            .rev()
            .filter(|&unit| self.is_unit(unit))
            .find_map(|unit| self.line(unit));
        match before {
            Some((index, _)) => Some(index),
            None => self
                .summary(station)
                .into_iter()
                .chain(self.when(station))
                .max()
                .or_else(|| self.heading(station)),
        }
    }

    /// Every paragraph a renumbering rewrites: the lines, the headings of the sections and the threads.
    pub(crate) fn referring(&self) -> Vec<usize> {
        let mut found: Vec<usize> = self.text.lines.iter().map(|line| line.index).collect();
        found.extend(self.stations.iter().filter_map(|&at| self.heading(at)));
        found.extend(self.text.threads.iter().map(|thread| thread.index));
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The new name of every branch that changed its name, by its place in this snapshot, given where each one is
    /// `after` (by identifier, through `moved`).
    pub(crate) fn renamed(
        &self,
        after: &Snapshot,
        moved: &[(String, String)],
    ) -> BTreeMap<usize, String> {
        self.tree
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(at, node)| {
                let id = moved
                    .iter()
                    .find_map(|(from, to)| (*from == node.id).then_some(to.as_str()))
                    .unwrap_or(&node.id);
                let now = after.code(after.at(id)?);
                (now != self.code(at)).then_some((at, now))
            })
            .collect()
    }
}
