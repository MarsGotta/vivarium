//! What Vivarium keeps of a folder being brought in, in `.vivarium/migration/<folder>.json` of the
//! space: the AI's proposal, what the author decided and the journal of the conversion.

use serde::{Deserialize, Serialize};

use super::units::Unit;
use super::view::{
    BibleKind, ConflictChoice, FileDecision, GroupDecision, GroupKind, MigrationProblem,
    MigrationReport,
};

/// Who knows a secret, and since which part.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct KnownBy {
    pub(crate) who: String,
    /// `always`, or a part of the manuscript.
    pub(crate) since: Option<String>,
}

/// One relationship or secret the AI proposed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AiItem {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) between: Vec<String>,
    pub(crate) label: Option<String>,
    pub(crate) known_by: Vec<KnownBy>,
    pub(crate) quote: String,
    pub(crate) draft_from: Option<String>,
}

/// What the AI proposed for one file of the bible.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct AiGroup {
    pub(crate) kind: GroupKind,
    pub(crate) source: String,
    pub(crate) items: Vec<AiItem>,
}

/// A name or label the author corrected.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Correction {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) label: Option<String>,
}

/// The conversion, as far as it went.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Applying {
    /// When it started: part of the name of the version from before.
    pub(crate) started_at: String,
    /// The title the work had when the conversion started: the names of the versions are made of it.
    pub(crate) title: String,
    /// The version from before.
    pub(crate) version: Option<String>,
    /// The folder of the space the work was made of, when it is not the work's own: a folder of `obras/`
    /// that became a work of its own beside the others.
    pub(crate) source: Option<String>,
    /// Every file the space held then, relative to the space.
    pub(crate) before_files: Vec<String>,
    /// What is done, in order.
    pub(crate) units: Vec<Unit>,
    /// The first unit not done.
    pub(crate) next: usize,
    /// Files made, relative to the space.
    pub(crate) created: Vec<String>,
    /// Originals moved to the archive, relative to the space.
    pub(crate) archived: Vec<String>,
    /// The hash of each file the conversion made, as it made it, to tell it from what the author edited since.
    pub(crate) written: std::collections::BTreeMap<String, String>,
    pub(crate) problem: Option<MigrationProblem>,
    /// The version of the converted work.
    pub(crate) after: Option<String>,
    pub(crate) report: Option<MigrationReport>,
    pub(crate) finished: bool,
    /// What the unit being done is called.
    pub(crate) current: Option<String>,
    /// Set on loading when the journal named a path outside what the conversion may touch.
    #[serde(skip)]
    pub(crate) refused: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Record {
    /// Whether the AI's proposal arrived.
    pub(crate) proposed: bool,
    pub(crate) ai: Vec<AiGroup>,
    pub(crate) decisions: Vec<(GroupKind, GroupDecision)>,
    pub(crate) corrections: Vec<Correction>,
    /// What the author decided about each file that cannot be read, by its path in the folder.
    pub(crate) unreadable: Vec<(String, FileDecision)>,
    /// What the author decided about each file that is already there, by its path in the space.
    pub(crate) conflicts: Vec<(String, ConflictChoice)>,
    pub(crate) applying: Option<Applying>,
    /// The name of the work the author chose.
    pub(crate) title: Option<String>,
    /// What the author chose each file of the bible, or each type of a graph's notes, to be.
    pub(crate) kinds: Vec<(String, BibleKind)>,
    /// The day the author said a branch was published, or that it is not: a branch with no day is a draft.
    pub(crate) published: Vec<(String, Option<String>)>,
}

impl Record {
    pub(crate) fn kind(&self, id: &str) -> Option<BibleKind> {
        self.kinds
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, kind)| *kind)
    }

    pub(crate) fn set_kind(&mut self, id: &str, kind: BibleKind) {
        self.kinds.retain(|(known, _)| known != id);
        self.kinds.push((id.to_owned(), kind));
    }

    /// What the author said of a branch: `Some(Some(day))` published, `Some(None)` a draft, `None` nothing.
    pub(crate) fn said_published(&self, id: &str) -> Option<&Option<String>> {
        self.published
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, day)| day)
    }

    pub(crate) fn say_published(&mut self, id: &str, day: Option<Option<String>>) {
        self.published.retain(|(known, _)| known != id);
        if let Some(day) = day {
            self.published.push((id.to_owned(), day));
        }
    }

    pub(crate) fn decision(&self, kind: GroupKind) -> GroupDecision {
        self.decisions
            .iter()
            .find(|(group, _)| *group == kind)
            .map_or(GroupDecision::Pending, |(_, decision)| *decision)
    }

    pub(crate) fn decide(&mut self, kind: GroupKind, decision: GroupDecision) {
        self.decisions.retain(|(group, _)| *group != kind);
        self.decisions.push((kind, decision));
    }

    pub(crate) fn unreadable_decision(&self, path: &str) -> Option<FileDecision> {
        self.unreadable
            .iter()
            .find(|(file, _)| file == path)
            .map(|(_, decision)| *decision)
    }

    pub(crate) fn decide_unreadable(&mut self, path: &str, decision: Option<FileDecision>) {
        self.unreadable.retain(|(file, _)| file != path);
        if let Some(decision) = decision {
            self.unreadable.push((path.to_owned(), decision));
        }
    }

    pub(crate) fn conflict_choice(&self, path: &str) -> Option<ConflictChoice> {
        self.conflicts
            .iter()
            .find(|(file, _)| file == path)
            .map(|(_, choice)| *choice)
    }

    pub(crate) fn choose_conflict(&mut self, path: &str, choice: Option<ConflictChoice>) {
        self.conflicts.retain(|(file, _)| file != path);
        if let Some(choice) = choice {
            self.conflicts.push((path.to_owned(), choice));
        }
    }

    pub(crate) fn name_of(&self, id: &str, fallback: &str) -> String {
        self.corrections
            .iter()
            .find(|item| item.id == id)
            .map_or_else(|| fallback.to_owned(), |item| item.name.clone())
    }

    pub(crate) fn label_of(&self, id: &str, fallback: Option<&String>) -> Option<String> {
        self.corrections
            .iter()
            .find(|item| item.id == id)
            .map_or_else(|| fallback.cloned(), |item| item.label.clone())
    }
}

/// Whether a path the journal names is a plain path inside the space, below `folder/` or, for the
/// author's skills, below `skills/`.
fn safe(path: &str, folder: &str, source: Option<&str>, skills: bool) -> bool {
    use std::path::{Component, Path};
    let path = Path::new(path);
    let space_wide = ["skills", "voice", "practice"];
    let plain = path.components().count() > 1
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
    let undotted = path
        .components()
        .all(|part| !part.as_os_str().as_encoded_bytes().starts_with(b"."));
    plain
        && undotted
        && (path.starts_with(folder)
            || source.is_some_and(|source| path.starts_with(source))
            || (skills && space_wide.iter().any(|dir| path.starts_with(dir))))
}

/// Whether a path is one of the originals that live in the space beside the folder and that the conversion
/// puts away: the author's voice skill, her practice guide, a README, a text she decided against. A
/// Markdown file below a folder of the space, with nothing hidden and nothing that is not a plain path.
fn beside_the_folder(path: &str) -> bool {
    use std::path::{Component, Path};
    let parts = Path::new(path);
    let plain = parts.components().all(|part| {
        matches!(part, Component::Normal(name) if !name.as_encoded_bytes().starts_with(b"."))
    });
    let depth = parts.components().count();
    plain && depth >= 2 && path.ends_with(".md")
}

/// Whether every path a unit names is one the journal may name.
fn unit_is_safe(unit: &super::units::Unit, folder: &str, source: Option<&str>) -> bool {
    unit.moves
        .iter()
        .all(|path| safe(path, folder, source, false) || beside_the_folder(path))
        && unit.writes.iter().all(|write| {
            safe(&write.target, folder, None, true)
                || (matches!(write.make, super::units::Make::Rewrite { .. })
                    && rewritable(&write.target))
        })
}

/// Whether a file of hers may have its links rewritten where it stands: a plain Markdown path in the space.
fn rewritable(path: &str) -> bool {
    use std::path::{Component, Path};
    path.ends_with(".md")
        && Path::new(path).components().all(|part| {
            matches!(part, Component::Normal(name) if !name.as_encoded_bytes().starts_with(b"."))
        })
}

/// Whether a folder a journal names is a plain folder of the space, below the top: no `..`, no link
/// notation, nothing hidden and none of the folders of the author's own layer.
fn plain_folder(path: &str) -> bool {
    use std::path::{Component, Path};
    let path = Path::new(path);
    let own = [
        "skills",
        "voice",
        "practice",
        "escritura",
        "marca",
        "redes",
        "output",
    ];
    path.components().count() >= 1
        && path.components().all(|part| {
            matches!(part, Component::Normal(name)
                if !name.as_encoded_bytes().starts_with(b".") && !own.iter().any(|own| *own == name))
        })
}

impl Applying {
    /// Drops every stored path that could lead out of the folder, and remembers that it did.
    pub(crate) fn sanitize(&mut self, folder: &str) {
        let before = (self.units.len(), self.before_files.len());
        // A source that is not a plain folder of the space is forgotten, and the journal refused.
        let named = self.source.clone();
        let source = named.as_deref().filter(|source| plain_folder(source));
        if named.is_some() && source.is_none() {
            self.source = None;
            self.refused = true;
        }
        self.units.retain(|unit| unit_is_safe(unit, folder, source));
        self.before_files.retain(|path| {
            safe(path, folder, source, true) || beside_the_folder(path) || rewritable(path)
        });
        self.created.retain(|path| safe(path, folder, None, true));
        self.archived
            .retain(|path| safe(path, folder, source, false) || beside_the_folder(path));
        if (self.units.len(), self.before_files.len()) != before {
            self.refused = true;
            self.next = self.next.min(self.units.len());
        }
    }
}
