//! A change an assistant proposes: the request the app itself would make, kept as data and shown in
//! plain words. It holds ids, names and text, never a path. Looking at it says whether it can be
//! applied now and what it would replace; only the author's acceptance applies it.

#[cfg(test)]
mod commands;
mod look;
mod passage;
mod settings;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub(crate) use look::{Looker, block_saying, said_in};
pub(crate) use passage::{NoteEdit, SceneEdit};
pub(crate) use settings::{ShownProperty, TemplateChange, TreeSetting};

use crate::ai::chat::ChatDecision;
use crate::payload::BranchMove;
use crate::property_views::{PropertyChange, PropertyValueView};
use crate::{DiscoveryChange, OutlineChange};

/// One variant per kind of change. A new thing the app learns to do is proposed by adding it here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ProposedChange {
    /// A root made of a template, with all it says at once.
    NewRoot {
        template: String,
        name: String,
        /// Its one line.
        #[serde(default)]
        #[ts(optional)]
        line: Option<String>,
        /// Its text, in Markdown.
        #[serde(default)]
        #[ts(optional)]
        text: Option<String>,
        #[serde(default)]
        properties: Vec<NewProperty>,
    },
    /// Something of a root that is not one of its properties.
    Root { root: String, edit: RootEdit },
    /// A change to a root's properties or connections, the one its page would make.
    Property {
        root: String,
        change: Box<PropertyChange>,
    },
    /// Who finds out what and when: a change its views make to a root.
    Discovery {
        root: String,
        change: Box<DiscoveryChange>,
    },
    /// Something of a part of the tree: a new one, its name, place, type, date or point of view.
    Part {
        /// The part; none for a new one.
        #[serde(default)]
        #[ts(optional)]
        part: Option<String>,
        edit: Box<PartEdit>,
    },
    /// A change the outline's views make.
    Outline { change: Box<OutlineChange> },
    /// A change to a template.
    Template {
        /// The template; none for a new one.
        #[serde(default)]
        #[ts(optional)]
        template: Option<String>,
        change: Box<TemplateChange>,
    },
    /// A setting of the tree.
    Tree { setting: Box<TreeSetting> },
    /// Something of the scenes of a part.
    Scene { part: String, edit: Box<SceneEdit> },
    /// Something of the notebook.
    Note {
        /// The note or entry; none for a new one.
        #[serde(default)]
        #[ts(optional)]
        note: Option<String>,
        edit: Box<NoteEdit>,
    },
    /// A change this version does not know: kept as it is written, shown and not applied.
    #[serde(untagged)]
    #[ts(skip)]
    Unknown(serde_json::Value),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PartEdit {
    /// A new branch inside another, or at the top; named when a name is given.
    New {
        #[serde(default)]
        #[ts(optional)]
        parent: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        level: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        name: Option<String>,
    },
    /// A name of the author's own; empty takes it away.
    Rename { name: String },
    /// Another place in the tree.
    Move { to: BranchMove },
    /// Another type; none takes it away.
    Type {
        #[serde(default)]
        #[ts(optional)]
        level: Option<String>,
    },
    /// The day it is planned to be delivered; none takes the date away.
    Planned {
        #[serde(default)]
        #[ts(optional)]
        day: Option<String>,
    },
    /// Who tells it; none leaves it to what holds it.
    PointOfView {
        #[serde(default)]
        #[ts(optional)]
        root: Option<String>,
    },
}

/// A property a new root starts with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewProperty {
    pub name: String,
    pub holds: String,
    pub value: PropertyValueView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RootEdit {
    Rename {
        to: String,
    },
    AddAlias {
        alias: String,
    },
    /// Puts it before another one in the order of the story, or after all of them.
    Order {
        #[serde(default)]
        #[ts(optional)]
        before: Option<String>,
    },
    RemoveAlias {
        alias: String,
    },
    /// Says «En una línea»; empty takes it out.
    Line {
        words: String,
    },
    Template {
        template: String,
    },
    /// Moves it to another group of its type.
    Move {
        group: String,
    },
    /// Marks it obsolete, pointing to another when one replaces it.
    Retire {
        #[serde(default)]
        #[ts(optional)]
        replacement: Option<String>,
    },
    BringBack,
}

impl ProposedChange {
    /// The root it changes, when it changes one that is there.
    pub(crate) fn root(&self) -> Option<&str> {
        match self {
            Self::NewRoot { .. }
            | Self::Part { .. }
            | Self::Outline { .. }
            | Self::Scene { .. }
            | Self::Note { .. }
            | Self::Template { .. }
            | Self::Tree { .. }
            | Self::Unknown(_) => None,
            Self::Root { root, .. }
            | Self::Property { root, .. }
            | Self::Discovery { root, .. } => Some(root),
        }
    }

    /// The one file of a root or a branch it writes, whose bytes before it are what the card's
    /// «Deshacer» puts back.
    pub(crate) fn file(&self) -> Option<&str> {
        match self {
            Self::Root {
                edit: RootEdit::Move { .. },
                ..
            } => None,
            Self::Part { part, edit } => match **edit {
                PartEdit::New { .. } | PartEdit::Move { .. } => None,
                _ => part.as_deref(),
            },
            Self::Scene { part, .. } => Some(part),
            Self::Note { note, .. } => note.as_deref(),
            _ => self.root(),
        }
    }

    /// The words of the change that «Editar» can rewrite, when it has them.
    pub(crate) fn words(&mut self) -> Option<&mut String> {
        match self {
            Self::NewRoot { name, .. } => Some(name),
            Self::Root { edit, .. } => root_words(edit),
            Self::Property { change, .. } => property_words(change),
            Self::Discovery { change, .. } => match change.as_mut() {
                DiscoveryChange::Believes { words, .. } => Some(words),
                _ => None,
            },
            _ => self.words_beyond_roots(),
        }
    }

    fn words_beyond_roots(&mut self) -> Option<&mut String> {
        match self {
            Self::Part { edit, .. } => part_words(edit),
            Self::Outline { change } => outline_words(change),
            Self::Scene { edit, .. } => edit.words(),
            Self::Note { edit, .. } => edit.words(),
            Self::Template { change, .. } => change.words(),
            Self::Tree { setting } => setting.words(),
            _ => None,
        }
    }
}

fn root_words(edit: &mut RootEdit) -> Option<&mut String> {
    match edit {
        RootEdit::Rename { to } => Some(to),
        RootEdit::AddAlias { alias } => Some(alias),
        RootEdit::Line { words } => Some(words),
        _ => None,
    }
}

fn part_words(edit: &mut PartEdit) -> Option<&mut String> {
    match edit {
        PartEdit::New { name, .. } => name.as_mut(),
        PartEdit::Rename { name } => Some(name),
        _ => None,
    }
}

fn outline_words(change: &mut OutlineChange) -> Option<&mut String> {
    match change {
        OutlineChange::Summary { text, .. } => Some(text),
        OutlineChange::Narrator { name, .. } | OutlineChange::Thread { name, .. } => Some(name),
        _ => None,
    }
}

fn property_words(change: &mut PropertyChange) -> Option<&mut String> {
    match change {
        PropertyChange::Put { value, .. } | PropertyChange::Replace { value, .. } => {
            match value.words.as_mut_slice() {
                // Who knows holds a state, not words of hers.
                [one] if value.who.is_none() && !one.ends_with(".md") => Some(one),
                _ => None,
            }
        }
        PropertyChange::Add { name, .. } => Some(name),
        PropertyChange::Rename { to, .. } => Some(to),
        PropertyChange::Connect { label, .. } | PropertyChange::Label { label, .. } => Some(label),
        _ => None,
    }
}

/// Where a branch was and where it is now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Moved {
    pub from: String,
    pub to: String,
}

/// The changes one card proposes, applied in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChangeCard {
    pub id: String,
    /// Why, in the assistant's words.
    pub rationale: String,
    pub items: Vec<ChangeItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChangeItem {
    pub change: ProposedChange,
    pub status: ChatDecision,
    /// What the ids of the change are called, as they were when it was proposed.
    #[ts(type = "Record<string, string>")]
    pub names: BTreeMap<String, String>,
    /// What it would replace, in words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before: Option<String>,
    /// What the file said of its target when it was proposed: it must still say it to be applied.
    #[ts(skip)]
    #[serde(default)]
    pub(crate) seen: String,
    /// What takes it back in the engine, when it is not the bytes of one file: the app's own token.
    #[ts(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) token: Option<String>,
    /// The branch it moved, once accepted: the screen follows the file that is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub moved: Option<Moved>,
    /// Why the last attempt to accept it wrote nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub blocked: Option<ChangeBlock>,
    /// Accepted, with the file kept as it was so that it can be taken back.
    #[serde(default)]
    pub undoable: bool,
}

/// Why a change cannot be applied, in a code that stays the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChangeBlock {
    /// What it changes is not there.
    Gone,
    /// What it changes says something else than when it was proposed.
    Changed,
    /// It already says that.
    AlreadySo,
    /// The name is in use.
    Taken,
    /// The app would refuse it.
    Refused,
}

impl ChangeItem {
    /// What the item changes, in the names of the work, for the logs.
    pub(crate) fn summary(&self) -> String {
        let name = |key: &str| self.names.get(key).map_or("", String::as_str);
        match &self.change {
            ProposedChange::NewRoot { template, name, .. } => format!("new {template}: {name}"),
            ProposedChange::Root { edit, .. } => {
                format!("{} · {}", name("root"), edit_summary(edit))
            }
            ProposedChange::Property { change, .. } => {
                let told = serde_json::to_string(change).unwrap_or_default();
                format!("{} · {told}", name("root"))
            }
            other => {
                let told = serde_json::to_string(other).unwrap_or_default();
                format!("{} · {told}", name("root"))
            }
        }
    }
}

fn edit_summary(edit: &RootEdit) -> String {
    serde_json::to_string(edit).unwrap_or_default()
}

impl ChangeCard {
    /// Whether the card can be taken back: something was accepted, and all of it can.
    pub(crate) fn can_reopen(&self) -> bool {
        let mut accepted = self
            .items
            .iter()
            .filter(|item| item.status == ChatDecision::Accepted)
            .peekable();
        accepted.peek().is_some() && accepted.all(|item| item.undoable)
    }

    /// Opens what was accepted again, under the next revision of the card's id.
    pub(crate) fn reopen(&mut self) -> Option<String> {
        if !self.can_reopen() {
            return None;
        }
        self.id = crate::roots::undo::next_id(&self.id);
        for item in &mut self.items {
            if item.status == ChatDecision::Accepted {
                item.status = ChatDecision::Open;
                item.undoable = false;
            }
        }
        Some(self.id.clone())
    }

    /// The name the pre-image of its change `at` is kept under.
    pub(crate) fn undo_key(&self, at: usize) -> String {
        format!("{}~{at}", self.id)
    }

    /// Whether any change still waits.
    pub(crate) fn waits(&self) -> bool {
        self.items
            .iter()
            .any(|item| item.status == ChatDecision::Open)
    }
}
