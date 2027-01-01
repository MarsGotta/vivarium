//! What the screens of the copy call a file: what the list of branches calls a branch today, with its place where the list does not
//! show it, the title a text gives itself, or its first words, as the Cuaderno names a note without one. Never its file name: with
//! none of those, the screens say its kind.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vivarium_core::{Kit, first_sentence, front_field, point_of_view, read_branch_header, split};

use crate::cloud::FileLevel;
use crate::engine::Engine;
use crate::kit::payload::TypeInfo;
use crate::store::Directory;
use crate::story::api::where_we_are::narrator_names;
use crate::tree::{self, Node};

/// The names of one reading of the space: each work's tree is read once.
pub(super) struct Names<'a> {
    engine: &'a Engine,
    root: &'a Path,
    trees: BTreeMap<String, Tree>,
}

/// A work's tree as one reading of the space has it.
struct Tree {
    folder: PathBuf,
    nodes: Vec<Node>,
    /// The name of who tells each branch, read the first time a row asks.
    tellers: OnceCell<Vec<Option<String>>>,
}

impl Tree {
    fn at(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.id == id)
    }

    /// The branch that holds the one at `inside`, which need not be there.
    fn holder(&self, inside: &str) -> Option<usize> {
        self.at(Path::new(inside).with_file_name("branch.md").to_str()?)
    }

    fn teller(&self, at: usize) -> Option<&str> {
        let tellers = self.tellers.get_or_init(|| {
            Directory::open(&self.folder).map_or_else(
                |_| Vec::new(),
                |directory| narrator_names(&self.folder, &directory, &self.nodes),
            )
        });
        tellers.get(at)?.as_deref()
    }
}

/// The work a path is in and the branch of it, when it is the file of a branch.
pub(super) fn branch_of(path: &str) -> Option<(&str, &str)> {
    let (work, inside) = path.split_once('/')?;
    (inside.starts_with("branches/") && inside.ends_with(".md")).then_some((work, inside))
}

/// What a branch that is not in the tree was called: its title, or its level and number as its file says them, with the place its
/// number has inside `holder`.
fn gone_branch(text: &str, kit: &Kit, holder: Option<&Node>) -> Option<String> {
    front_field(text, "title").or_else(|| {
        let header = read_branch_header(split(text).front)?;
        let level = kit.types.iter().find(|level| level.id == header.level)?;
        let number = header.number.or(header.order)?;
        let group = holder.and_then(Node::number_text);
        let place = group.and_then(|group| tree::place_label(&group, level, number));
        Some(place.unwrap_or_else(|| level.label_for(number)))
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

    /// The name of the file at `path`, whose text is `text` where it can be read. A branch known only by its number goes with its
    /// place, «5 (III)»: «Parte (III)» could be any.
    pub(super) fn of(&mut self, path: &str, text: Option<&str>) -> Option<String> {
        if !path.ends_with(".md") {
            return None;
        }
        let Some((work, inside)) = branch_of(path) else {
            return text.and_then(own_words);
        };
        let (engine, folder) = (self.engine, self.root.join(work));
        let tree = self.tree(work);
        if let Some(at) = tree.at(inside) {
            return Some(match tree.nodes[at].title {
                None => tree::code_label(&tree.nodes, at),
                Some(_) => tree.nodes[at].label.clone(),
            });
        }
        let holder = tree.holder(inside).map(|at| &tree.nodes[at]);
        let text = text?;
        gone_branch(text, &engine.work_kit(&folder), holder)
            .or_else(|| first_sentence(split(text).body))
    }

    /// The same as a row of the list of changes says it: with who tells it after a branch that has no title, «5 (III) · Iris».
    pub(super) fn in_a_row(&mut self, path: &str, text: Option<&str>) -> Option<String> {
        let name = self.of(path, text)?;
        Some(match self.teller(path, text) {
            Some(teller) => format!("{name} · {teller}"),
            None => name,
        })
    }

    fn teller(&mut self, path: &str, text: Option<&str>) -> Option<String> {
        let (work, inside) = branch_of(path)?;
        let tree = self.tree(work);
        let at = match tree.at(inside) {
            Some(at) => tree.nodes[at].title.is_none().then_some(at)?,
            // One that is gone takes its holder's, unless its file has a title or a teller of its own.
            None if front_field(text?, "title").is_none() && point_of_view(text?).is_none() => {
                tree.holder(inside)?
            }
            None => return None,
        };
        tree.teller(at).map(str::to_owned)
    }

    /// What the tree calls the text at `path`; none for one that has no type or is not in it.
    pub(super) fn level(&mut self, path: &str) -> Option<FileLevel> {
        let (work, inside) = branch_of(path)?;
        let tree = self.tree(work);
        let node = &tree.nodes[tree.at(inside)?];
        let TypeInfo { noun, gender, .. } = TypeInfo::from(&node.level);
        node.typed.then_some(FileLevel { noun, gender })
    }

    fn tree(&mut self, work: &str) -> &Tree {
        self.trees.entry(work.to_owned()).or_insert_with(|| {
            let folder = self.root.join(work);
            let kit = self.engine.work_kit(&folder);
            Tree {
                nodes: tree::scan(&folder, &kit),
                tellers: OnceCell::new(),
                folder,
            }
        })
    }
}
