//! What a proposed change finds in the work: whether it can be applied now, what it would replace and
//! what its ids are called. It reads and writes nothing. Changes of one card are looked at in order, each
//! over what the ones before it would leave.

pub(crate) use crate::team::proposals::changes::look::passage::block_saying;
pub(crate) use crate::team::proposals::changes::look::property::said_in;

use std::collections::BTreeMap;
use std::path::Path;

use vivarium_core::{Gender, Kit, normalize_name, split};

use crate::kit::payload::RootType;
use crate::roots;
use crate::store::{Directory, layout};
use crate::team::proposals::changes::{ChangeBlock, ProposedChange};
use crate::tree::{self, Node};

/// Why a change cannot be applied: the code the card keeps, and what the assistant is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub(crate) block: ChangeBlock,
    pub(crate) why: String,
}

pub(crate) fn refusal(block: ChangeBlock, why: impl Into<String>) -> Refusal {
    Refusal {
        block,
        why: why.into(),
    }
}

/// What looking at one change says.
#[derive(Debug, Clone, Default)]
pub(crate) struct Looked {
    /// What the file says of the target now.
    pub(crate) seen: String,
    /// What it would replace, in words.
    pub(crate) before: Option<String>,
    pub(crate) names: BTreeMap<String, String>,
}

pub(crate) struct Looker<'a> {
    work: &'a Directory,
    kit: &'a Kit,
    types: &'a [RootType],
    nodes: Vec<Node>,
    /// The roots as the changes looked at so far would leave them.
    simulated: BTreeMap<String, String>,
    /// The names the new roots looked at so far would take.
    taken: Vec<String>,
    /// What the changes looked at so far take to another place: once they are made each has another id,
    /// and what names the old one does not find it.
    moved: Vec<String>,
    /// Whether what is found is told to a model: a root kept from the team is then not there.
    for_team: bool,
}

impl<'a> Looker<'a> {
    pub(crate) fn new(work: &'a Directory, kit: &'a Kit, types: &'a [RootType]) -> Self {
        Self {
            work,
            kit,
            types,
            nodes: tree::scan_open(work, kit),
            simulated: BTreeMap::new(),
            taken: Vec::new(),
            moved: Vec::new(),
            for_team: false,
        }
    }

    /// The same, for what an assistant is told: a name only a root kept from the team has is free here,
    /// and the clash is said to the author when she accepts.
    pub(crate) fn for_team(mut self) -> Self {
        self.for_team = true;
        self
    }

    /// Whether the root `id` is one an assistant may be told about.
    pub(crate) fn shown(&self, id: &str) -> Result<(), Refusal> {
        self.root(id).map(drop)
    }

    pub(crate) fn look(&mut self, change: &ProposedChange) -> Result<Looked, Refusal> {
        self.names_moved(change)?;
        match change {
            ProposedChange::NewRoot { .. } => self.new_root(change),
            ProposedChange::Root { root, edit } => self.entry(root, edit),
            ProposedChange::Property { root, change } => self.property(root, change),
            ProposedChange::Discovery { root, change } => self.discovery(root, change),
            ProposedChange::Part { part, edit } => self.tree(part.as_deref(), edit),
            ProposedChange::Outline { change } => self.outline(change),
            ProposedChange::Scene { part, edit } => self.scene(part, edit),
            ProposedChange::Note { note, edit } => self.note(note.as_deref(), edit),
            _ => self.settings(change),
        }
    }

    /// Refuses a change that names what an earlier one moves, by its id or as a root writes it.
    fn names_moved(&self, change: &ProposedChange) -> Result<(), Refusal> {
        if self.moved.is_empty() {
            return Ok(());
        }
        let from = change.root().unwrap_or(super::ANY_ROOT);
        let named = said_in(change).into_iter().find_map(|word| {
            let referred = roots::reference_path(from, &word);
            self.moved
                .iter()
                .find(|id| **id == word || referred.as_deref() == Some(Path::new(id.as_str())))
        });
        let why = |id: &String| {
            format!(
                "an earlier change of this card gives {id} another id, as what moves or takes a part inside does: put this one before it, or propose it once that card is accepted"
            )
        };
        named.map_or(Ok(()), |id| Err(refusal(ChangeBlock::Refused, why(id))))
    }

    /// Notes that the branch at `at`, with all it holds, will be somewhere else.
    fn leaves(&mut self, at: usize) {
        let held = (0..self.nodes.len()).filter(|&one| {
            std::iter::successors(Some(one), |&inner| self.nodes[inner].parent).any(|up| up == at)
        });
        let ids: Vec<String> = held.map(|one| self.nodes[one].id.clone()).collect();
        self.moved.extend(ids);
    }

    /// A branch that is one file becomes a folder when another goes into it, and its text takes another id.
    fn opens(&mut self, parent: Option<usize>) {
        let leaf = parent.map(|parent| &self.nodes[parent]);
        let leaf = leaf.filter(|node| node.dir.is_none());
        self.moved.extend(leaf.map(|node| node.id.clone()));
    }

    /// A change to the templates or to the settings, or one this version does not know.
    fn settings(&mut self, change: &ProposedChange) -> Result<Looked, Refusal> {
        match change {
            ProposedChange::Template { template, change } => {
                self.template_change(template.as_deref(), change)
            }
            ProposedChange::Tree { setting } => self.tree_setting(setting),
            _ => Err(refusal(ChangeBlock::Refused, "a change of a newer version")),
        }
    }

    /// What a root that goes to the team says, as the changes looked at so far would leave it.
    pub(crate) fn root(&self, id: &str) -> Result<String, Refusal> {
        if let Some(simulated) = self.simulated.get(id) {
            return Ok(simulated.clone());
        }
        let gone = || {
            refusal(
                ChangeBlock::Gone,
                format!("there is no root with the id {id}"),
            )
        };
        if !layout::is_root_file(Path::new(id)) || roots::kept_from_team(self.work, id) {
            return Err(gone());
        }
        let bytes = self.work.read(Path::new(id)).map_err(|_| gone())?;
        String::from_utf8(bytes).map_err(|_| gone())
    }

    /// Refuses a change that would take the place of words that refer to a root kept from the team:
    /// they are not shown, and what is not shown is not written over.
    fn unspoken<'s>(
        &self,
        from: &str,
        said: impl IntoIterator<Item = &'s str>,
    ) -> Result<(), Refusal> {
        let kept = said
            .into_iter()
            .any(|words| roots::speaks_of_kept(self.work, from, words));
        if kept {
            let why = "the author changes that one herself";
            return Err(refusal(ChangeBlock::Refused, why));
        }
        Ok(())
    }

    /// Whether `path` is a file that is there and does not go to the team.
    fn keeps(&self, path: &Path) -> bool {
        let kept = |id| roots::kept_from_team(self.work, id);
        self.work.read(path).is_ok() && path.to_str().is_some_and(kept)
    }

    /// What the root `id` is called.
    fn name_of(&self, id: &str) -> Result<String, Refusal> {
        Ok(title(&self.root(id)?, id))
    }

    /// The root another root writes as `reference`, with its name.
    fn referenced(&self, from: &str, reference: &str) -> Result<String, Refusal> {
        let path = roots::reference_path(from, reference);
        let id = path
            .as_deref()
            .and_then(Path::to_str)
            .ok_or_else(|| refusal(ChangeBlock::Gone, format!("{reference} is no root")))?;
        self.name_of(id)
    }

    /// Says in `names` what the branch a root writes as `since` is called.
    fn since(
        &self,
        root: &str,
        since: &str,
        names: &mut BTreeMap<String, String>,
    ) -> Result<(), Refusal> {
        let path = roots::reference_path(root, since);
        let at = self
            .nodes
            .iter()
            .position(|node| path.as_deref() == Some(Path::new(&node.id)))
            .ok_or_else(|| {
                refusal(
                    ChangeBlock::Gone,
                    format!("there is no branch called {since}"),
                )
            })?;
        self.branch_called(at, names);
        Ok(())
    }

    /// Says in `names` what the branch at `at` is called, with its type's noun.
    fn branch_called(&self, at: usize, names: &mut BTreeMap<String, String>) {
        let level = &self.nodes[at].level;
        names.insert("since".to_owned(), tree::short_label(&self.nodes, at));
        names.insert("sinceNoun".to_owned(), level.noun.clone());
        let gender = match level.gender {
            Gender::Masculine => "masculine",
            Gender::Feminine => "feminine",
        };
        names.insert("sinceGender".to_owned(), gender.to_owned());
    }

    /// Whether another root already answers to `name`.
    fn name_taken(&self, name: &str, but: Option<&str>) -> bool {
        let wanted = normalize_name(name);
        self.taken.contains(&wanted)
            || roots::root_sources(self.work)
                .iter()
                .filter(|root| Some(root.id.as_str()) != but)
                .filter(|root| {
                    !self.for_team
                        || !(roots::withheld(&root.source)
                            || roots::kept_from_team(self.work, &root.id))
                })
                .any(|root| {
                    std::iter::once(root.name.as_str())
                        .chain(root.aliases())
                        .any(|one| normalize_name(one) == wanted)
                })
    }
}

/// The title of a root's file, or its file's name.
fn title(source: &str, id: &str) -> String {
    vivarium_core::field(split(source).front, "title")
        .filter(|title| !title.trim().is_empty())
        .or_else(|| {
            let stem = Path::new(id).file_stem().and_then(|stem| stem.to_str());
            stem.map(str::to_owned)
        })
        .unwrap_or_default()
}

mod discovery;
mod entry;
mod outline;
mod parts;
mod passage;
mod property;
mod settings;
