//! What the screens of the copy call a file: what the list of branches calls a branch today, the title a text gives itself, or its
//! first words, as the Cuaderno names a note without one. Never its file name: with none of those, the screens say its kind.

use std::collections::BTreeMap;
use std::path::Path;

use vivarium_core::{first_sentence, front_field, read_branch_header, split};

use super::super::Engine;
use crate::tree;
use vivarium_core::Kit;

/// The names of one reading of the space: each work's tree is read once.
pub(super) struct Names<'a> {
    engine: &'a Engine,
    root: &'a Path,
    trees: BTreeMap<String, BTreeMap<String, String>>,
}

/// The work a path is in and the branch of it, when it is the file of a branch.
pub(super) fn branch_of(path: &str) -> Option<(&str, &str)> {
    let (work, inside) = path.split_once('/')?;
    (inside.starts_with("branches/") && inside.ends_with(".md")).then_some((work, inside))
}

/// What a branch that is not in the tree was called: its title, or its level and number as its file says them.
fn gone_branch(text: &str, kit: &Kit) -> Option<String> {
    front_field(text, "title").or_else(|| {
        let header = read_branch_header(split(text).front)?;
        let level = kit.types.iter().find(|level| level.id == header.level)?;
        Some(level.label_for(header.number.or(header.order)?))
    })
}

fn own_words(text: &str) -> Option<String> {
    front_field(text, "title").or_else(|| first_sentence(split(text).body))
}

impl<'a> Names<'a> {
    pub(super) fn new(engine: &'a Engine, root: &'a Path) -> Self {
        Names {
            engine,
            root,
            trees: BTreeMap::new(),
        }
    }

    /// The name of the file at `path`, whose text is `text` where it can be read.
    pub(super) fn of(&mut self, path: &str, text: Option<&str>) -> Option<String> {
        if !path.ends_with(".md") {
            return None;
        }
        let Some((work, inside)) = branch_of(path) else {
            return text.and_then(own_words);
        };
        if let Some(label) = self.tree(work).get(inside) {
            return Some(label.clone());
        }
        let kit = self.engine.work_kit(&self.root.join(work));
        let text = text?;
        gone_branch(text, &kit).or_else(|| first_sentence(split(text).body))
    }

    fn tree(&mut self, work: &str) -> &BTreeMap<String, String> {
        self.trees.entry(work.to_owned()).or_insert_with(|| {
            let folder = self.root.join(work);
            let kit = self.engine.work_kit(&folder);
            tree::scan(&folder, &kit)
                .into_iter()
                .map(|node| (node.id, node.label))
                .collect()
        })
    }
}
