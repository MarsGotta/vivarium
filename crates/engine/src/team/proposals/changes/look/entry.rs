//! Looking at a new root and at what of a root is not one of its properties.

use std::collections::BTreeMap;
use std::path::Path;

use vivarium_core::{Data, RootHeader, normalize_name, read_front, split};

use crate::kit::payload::RootType;
use crate::kit::templates::{self, BLANK};
use crate::roots;
use crate::roots::property_views::PropertyChange;
use crate::roots::property_views::change::{changed, described};
use crate::store;
use crate::team::proposals::changes::look::property::known_kind;
use crate::team::proposals::changes::look::{Looked, Looker, Refusal, refusal, title};
use crate::team::proposals::changes::{ChangeBlock, NewProperty, ProposedChange, RootEdit};

fn already() -> Refusal {
    refusal(ChangeBlock::AlreadySo, "it already says that")
}

fn refused(why: impl Into<String>) -> Refusal {
    refusal(ChangeBlock::Refused, why)
}

fn said(front: &str, key: &str) -> String {
    vivarium_core::field(front, key).unwrap_or_default()
}

impl Looker<'_> {
    fn template(&self, id: &str) -> Result<RootType, Refusal> {
        let offered = || self.types.iter().filter(|kind| !kind.unlisted);
        offered()
            .find(|kind| kind.id == id)
            .cloned()
            .or_else(|| (id == BLANK).then(templates::blank_type))
            .ok_or_else(|| {
                let known: Vec<&str> = offered().map(|kind| kind.id.as_str()).collect();
                refusal(
                    ChangeBlock::Gone,
                    format!(
                        "there is no template {id}; the work has: {}",
                        known.join(", ")
                    ),
                )
            })
    }

    fn free_name(&self, name: &str, but: Option<&str>) -> Result<(), Refusal> {
        if name.trim().is_empty() || name.contains(['\n', '\0']) {
            return Err(refused("a root needs a name, in one line"));
        }
        if self.name_taken(name.trim(), but) {
            return Err(refusal(
                ChangeBlock::Taken,
                format!("a root is already called {name}; change that one"),
            ));
        }
        Ok(())
    }

    pub(super) fn new_root(&mut self, change: &ProposedChange) -> Result<Looked, Refusal> {
        let ProposedChange::NewRoot {
            template,
            name,
            text,
            properties,
            ..
        } = change
        else {
            return Err(refused("not a new root"));
        };
        let kind = self.template(template)?;
        self.free_name(name, None)?;
        if text.as_ref().is_some_and(|text| text.contains('\0')) {
            return Err(refused("the text cannot be written"));
        }
        let mut looked = Looked::default();
        looked
            .names
            .insert("template".to_owned(), kind.label.clone());
        self.new_properties(&kind, name, properties, &mut looked.names)?;
        self.taken.push(normalize_name(name.trim()));
        Ok(looked)
    }

    /// Whether a new root can start with these properties, and what their references are called.
    fn new_properties(
        &self,
        kind: &RootType,
        name: &str,
        properties: &[NewProperty],
        names: &mut BTreeMap<String, String>,
    ) -> Result<(), Refusal> {
        let source = roots::turned(&roots::template(kind, name.trim(), "2000-01-01"));
        let mut front = split(&source).front.to_owned();
        // Where a new root of the template would be, for what it says relatively.
        let at = format!("roots/{}/new.md", kind.folder);
        for property in properties {
            known_kind(&property.holds)?;
            self.property_value(&at, &property.holds, &property.value, names)?;
            front = with_property(&front, property)
                .ok_or_else(|| refused(format!("{} cannot be added", property.name)))?;
        }
        Ok(())
    }

    pub(super) fn entry(&mut self, root: &str, edit: &RootEdit) -> Result<Looked, Refusal> {
        let source = self.root(root)?;
        let front = split(&source).front;
        if *edit != RootEdit::BringBack && said(front, "status") == "deprecated" {
            return Err(refusal(ChangeBlock::Gone, "that root is retired"));
        }
        let mut looked = Looked::default();
        looked.names.insert("root".to_owned(), title(&source, root));
        self.edit_of((root, front), edit, &mut looked)?;
        self.keep_whether_retired(root, &source, edit);
        if matches!(edit, RootEdit::Move { .. }) {
            self.moved.push(root.to_owned());
        }
        Ok(looked)
    }

    /// The changes of the card that come after one that retires a root, or brings it back, are looked at over it so.
    fn keep_whether_retired(&mut self, root: &str, source: &str, edit: &RootEdit) {
        let parts = split(source);
        let header = RootHeader::read(parts.front);
        let front = match edit {
            RootEdit::Retire { replacement } => {
                let target = replacement.as_ref().map(|target| format!("/{target}"));
                header.and_then(|header| header.deprecated(target.as_deref()))
            }
            RootEdit::BringBack => header.and_then(|header| header.reactivated()),
            _ => None,
        };
        if let Some(front) = front {
            let next = format!("{}{front}{}", parts.bom, parts.body);
            self.simulated.insert(root.to_owned(), next);
        }
    }

    /// Whether this edit can be made to the root now, and what it would replace.
    fn edit_of(
        &self,
        (root, front): (&str, &str),
        edit: &RootEdit,
        looked: &mut Looked,
    ) -> Result<(), Refusal> {
        match edit {
            RootEdit::Retire { replacement } => {
                self.retired((root, front), replacement.as_deref(), looked)
            }
            RootEdit::BringBack => brought_back(front, looked),
            RootEdit::Order { before } => self.ordered(front, before.as_deref(), looked),
            RootEdit::Template { template } => self.retemplated(front, template, looked),
            RootEdit::Move { group } => self.moved(root, group, looked),
            _ => self.words_of((root, front), edit, looked),
        }
    }

    /// An edit that is said with words of its own.
    fn words_of(
        &self,
        (root, front): (&str, &str),
        edit: &RootEdit,
        looked: &mut Looked,
    ) -> Result<(), Refusal> {
        match edit {
            RootEdit::Rename { to } => self.renamed(root, to, looked),
            RootEdit::AddAlias { alias } => aliased(front, alias, looked),
            RootEdit::RemoveAlias { alias } => unaliased(front, alias, looked),
            RootEdit::Line { words } => lined(front, words, looked),
            _ => Err(refused("that is not said with words")),
        }
    }

    fn renamed(&self, root: &str, to: &str, looked: &mut Looked) -> Result<(), Refusal> {
        let now = self.name_of(root)?;
        if now == to.trim() {
            return Err(already());
        }
        self.free_name(to, Some(root))?;
        looked.seen.clone_from(&now);
        looked.before = Some(now);
        Ok(())
    }

    fn retemplated(&self, front: &str, template: &str, looked: &mut Looked) -> Result<(), Refusal> {
        let kind = self.template(template)?;
        let now = said(front, "type");
        if now == kind.id {
            return Err(already());
        }
        looked.names.insert("template".to_owned(), kind.label);
        looked.before = self
            .types
            .iter()
            .find(|one| one.id == now)
            .map(|one| one.label.clone());
        looked.seen = now;
        Ok(())
    }

    fn moved(&self, root: &str, group: &str, looked: &mut Looked) -> Result<(), Refusal> {
        let now = roots::membership(Path::new(root)).unwrap_or_default();
        if now == group {
            return Err(already());
        }
        let kind = said(split(&self.root(root)?).front, "type");
        let catalogue = roots::catalogue(self.work.path(), self.types)
            .map_err(|_| refused("the roots cannot be listed"))?;
        let groups = || catalogue.groups.iter().filter(|one| one.type_id == kind);
        let found = groups().find(|one| one.id == group).ok_or_else(|| {
            let known: Vec<&str> = groups().map(|one| one.id.as_str()).collect();
            refusal(
                ChangeBlock::Gone,
                format!(
                    "there is no group {group}; its template has: {}",
                    known.join(", ")
                ),
            )
        })?;
        looked.names.insert("group".to_owned(), found.name.clone());
        looked.seen = now;
        Ok(())
    }

    /// The app says at accepting whether the event's words already place it.
    fn ordered(
        &self,
        front: &str,
        before: Option<&str>,
        looked: &mut Looked,
    ) -> Result<(), Refusal> {
        if let Some(other) = before {
            looked
                .names
                .insert("target".to_owned(), self.name_of(other)?);
        }
        looked.seen = store::hash(front.as_bytes());
        Ok(())
    }

    fn retired(
        &self,
        (root, front): (&str, &str),
        replacement: Option<&str>,
        looked: &mut Looked,
    ) -> Result<(), Refusal> {
        if let Some(other) = replacement {
            if other == root {
                return Err(refused("a root cannot replace itself"));
            }
            looked
                .names
                .insert("replacement".to_owned(), self.name_of(other)?);
        }
        let target = replacement.map(|target| format!("/{target}"));
        RootHeader::read(front)
            .and_then(|header| header.deprecated(target.as_deref()))
            .ok_or_else(|| refused("it cannot be retired"))?;
        looked.seen = said(front, "status");
        Ok(())
    }
}

fn aliased(front: &str, alias: &str, looked: &mut Looked) -> Result<(), Refusal> {
    let header = RootHeader::read(front)
        .filter(RootHeader::can_append_alias)
        .ok_or_else(|| refused("its aliases cannot be edited"))?;
    let aliases = header.aliases();
    let wanted = normalize_name(alias);
    if aliases.iter().any(|one| normalize_name(one) == wanted) {
        return Err(already());
    }
    if wanted.is_empty() || alias.contains(['\n', '\0']) {
        return Err(refused("an alias needs words"));
    }
    looked.seen = aliases.join("\n");
    Ok(())
}

fn unaliased(front: &str, alias: &str, looked: &mut Looked) -> Result<(), Refusal> {
    let aliases = RootHeader::read(front)
        .map(|header| header.aliases())
        .unwrap_or_default();
    if !aliases.iter().any(|one| one == alias) {
        let why = format!("it has no other name written {alias}");
        return Err(refusal(ChangeBlock::Gone, why));
    }
    looked.seen = aliases.join("\n");
    Ok(())
}

fn lined(front: &str, words: &str, looked: &mut Looked) -> Result<(), Refusal> {
    let now = read_front(front)
        .and_then(|data| data.get("description").and_then(Data::word))
        .unwrap_or_default();
    if now == words.trim() {
        return Err(already());
    }
    described(front, words.trim()).ok_or_else(|| refused("its line cannot be written"))?;
    looked.before = Some(now.clone()).filter(|now| !now.is_empty());
    looked.seen = now;
    Ok(())
}

fn brought_back(front: &str, looked: &mut Looked) -> Result<(), Refusal> {
    if said(front, "status") != "deprecated" {
        return Err(already());
    }
    RootHeader::read(front)
        .and_then(|header| header.reactivated())
        .ok_or_else(|| refused("it cannot be brought back"))?;
    looked.seen = "deprecated".to_owned();
    Ok(())
}

/// The header of a new root with one of its first properties, added when the template has not.
fn with_property(front: &str, property: &NewProperty) -> Option<String> {
    let add = PropertyChange::Add {
        name: property.name.clone(),
        holds: property.holds.clone(),
    };
    let added = changed(front, &add).unwrap_or_else(|| front.to_owned());
    changed(
        &added,
        &PropertyChange::Put {
            name: property.name.clone(),
            value: property.value.clone(),
        },
    )
}
