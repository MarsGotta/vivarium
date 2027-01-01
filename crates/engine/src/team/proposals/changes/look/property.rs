//! Looking at a change to a root's properties or connections: the same one its page would make, tried
//! on the file without writing it.

use std::collections::BTreeMap;

use vivarium_core::{
    Data, Holds, Property, properties_of, read_connections, read_front, read_label, same_property,
    split,
};

use crate::roots::property_views::change::changed;
use crate::roots::property_views::{PropertyChange, PropertyValueView};
use crate::roots::{self, property_views as views};
use crate::team::proposals::changes::ChangeBlock;
use crate::team::proposals::changes::look::{Looked, Looker, Refusal, refusal, title};

/// How a reference's name is kept among the names of an item, apart from the rest.
fn reference_key(reference: &str) -> String {
    format!("ref:{reference}")
}

/// The states who knows can hold.
const STATES: [&str; 3] = ["knows", "suspects", "not-yet"];
/// Whoever reads, who is no root.
const READER: &str = vivarium_core::READER;

fn refused(why: impl Into<String>) -> Refusal {
    refusal(ChangeBlock::Refused, why)
}

fn properties(front: &str) -> Vec<Property> {
    read_front(front).map_or_else(Vec::new, |data: Data| properties_of(&data))
}

fn property_named(front: &str, name: &str) -> Option<Property> {
    properties(front)
        .into_iter()
        .find(|one| same_property(&one.name, name))
}

/// The property a change names, when it names one.
fn name_in(change: &PropertyChange) -> Option<&str> {
    match change {
        PropertyChange::Add { name, .. }
        | PropertyChange::Put { name, .. }
        | PropertyChange::Replace { name, .. }
        | PropertyChange::RemoveValue { name, .. }
        | PropertyChange::Rename { name, .. }
        | PropertyChange::Options { name, .. }
        | PropertyChange::Remove { name } => Some(name),
        PropertyChange::Connect { .. }
        | PropertyChange::Disconnect { .. }
        | PropertyChange::Label { .. } => None,
    }
}

impl Looker<'_> {
    pub(super) fn property(
        &mut self,
        root: &str,
        change: &PropertyChange,
    ) -> Result<Looked, Refusal> {
        let source = self.root(root)?;
        let turned = roots::turned(&source);
        let parts = split(&turned);
        self.disconnects_kept(root, change)?;
        if vivarium_core::field(parts.front, "status").as_deref() == Some("deprecated") {
            return Err(refusal(ChangeBlock::Gone, "that root is retired"));
        }
        let mut looked = Looked::default();
        looked.names.insert("root".to_owned(), title(&source, root));
        self.names_of(root, parts.front, change, &mut looked.names)?;
        let next = tried(parts.front, change)?;
        looked.seen = target(parts.front, change);
        let words = replaced(parts.front, change);
        let whole = taken(parts.front, change);
        let said = words.iter().flatten().chain(&whole);
        self.unspoken(root, said.map(String::as_str))?;
        let holds_roots = name_in(change)
            .and_then(|name| property_named(parts.front, name))
            .is_some_and(|one| one.holds == Holds::Root);
        looked.before = words.map(|words| self.said(root, holds_roots, &words));
        let next = format!("{}{next}{}", parts.bom, parts.body);
        self.simulated.insert(root.to_owned(), next);
        Ok(looked)
    }

    /// A connection to a root kept from the team is answered as no connection at all.
    fn disconnects_kept(&self, root: &str, change: &PropertyChange) -> Result<(), Refusal> {
        let PropertyChange::Disconnect { with } = change else {
            return Ok(());
        };
        let path = roots::reference_path(root, with);
        if path.is_some_and(|path| self.keeps(&path)) {
            return Err(refusal(ChangeBlock::AlreadySo, "it already says that"));
        }
        Ok(())
    }

    /// Words of a value as they are said: a reference to a root by its name.
    fn said(&self, root: &str, holds_roots: bool, words: &[String]) -> String {
        words
            .iter()
            .map(|word| match self.referenced(root, word) {
                Ok(name) if holds_roots => name,
                _ => word.clone(),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Checks what a change refers to, and says in `names` what each is called.
    fn names_of(
        &self,
        root: &str,
        front: &str,
        change: &PropertyChange,
        names: &mut BTreeMap<String, String>,
    ) -> Result<(), Refusal> {
        match change {
            PropertyChange::Put { name, value } | PropertyChange::Replace { name, value, .. } => {
                let holds = property_named(front, name)
                    .ok_or_else(|| absent(name))?
                    .holds;
                self.property_value(root, holds.word(), value, names)
            }
            PropertyChange::Connect { with, since, .. } => {
                let other = self.referenced(root, with)?;
                if roots::reference_path(root, with).is_some_and(|path| path.as_os_str() == root) {
                    return Err(refused("a root cannot be connected with itself"));
                }
                names.insert("with".to_owned(), other);
                since
                    .as_deref()
                    .map_or(Ok(()), |since| self.since(root, since, names))
            }
            PropertyChange::Disconnect { with } => {
                let other = self.referenced(root, with).unwrap_or_else(|_| with.clone());
                names.insert("with".to_owned(), other);
                Ok(())
            }
            PropertyChange::Label { since, .. } => since
                .as_deref()
                .map_or(Ok(()), |since| self.since(root, since, names)),
            _ => Ok(()),
        }
    }

    /// Checks a value of a property that holds `holds`, said by the root at `root`.
    pub(super) fn property_value(
        &self,
        root: &str,
        holds: &str,
        value: &PropertyValueView,
        names: &mut BTreeMap<String, String>,
    ) -> Result<(), Refusal> {
        if value.words.iter().any(|word| word.contains('\0')) {
            return Err(refused("the value cannot be written"));
        }
        let holds = Holds::read(holds);
        shaped(&holds, value)?;
        let roots_said = (holds == Holds::Root).then_some(&value.words);
        let people = value.who.iter().filter(|who| *who != READER);
        for reference in roots_said
            .into_iter()
            .flatten()
            .chain(people)
            .chain(&value.of)
        {
            names.insert(reference_key(reference), self.referenced(root, reference)?);
        }
        value
            .since
            .as_deref()
            .map_or(Ok(()), |since| self.since(root, since, names))
    }
}

/// A value says only what its property takes, so that the card can show all of it.
fn shaped(holds: &Holds, value: &PropertyValueView) -> Result<(), Refusal> {
    let knows = *holds == Holds::WhoKnows;
    if knows {
        let state = matches!(value.words.as_slice(), [one] if STATES.contains(&one.as_str()));
        if value.who.is_none() || !state {
            return Err(refused(
                "who knows takes who, and one of knows, suspects or not-yet",
            ));
        }
    } else if value.who.is_some() {
        return Err(refused("who is only for a property that holds who knows"));
    }
    if value.of.is_some() && *holds != Holds::TextPerRoot {
        return Err(refused(
            "of is only for a property that holds a text per root",
        ));
    }
    Ok(())
}

/// A new property holds one of the kinds Vivarium knows, never a word of the model's.
pub(super) fn known_kind(holds: &str) -> Result<(), Refusal> {
    match Holds::read(holds) {
        Holds::Unknown(_) => Err(refused(
            "holds is one of text, list, option, root, moment, who-knows or text-per-root",
        )),
        _ => Ok(()),
    }
}

fn absent(name: &str) -> Refusal {
    refusal(
        ChangeBlock::Gone,
        format!("the root has no property {name}: add it first, in the same card"),
    )
}

/// The header as the change would leave it.
fn tried(front: &str, change: &PropertyChange) -> Result<String, Refusal> {
    if let Some(name) = name_in(change) {
        let there = property_named(front, name).is_some();
        match change {
            PropertyChange::Add { .. } if there => {
                return Err(refusal(
                    ChangeBlock::AlreadySo,
                    format!("it has {name} already"),
                ));
            }
            PropertyChange::Add { holds, .. } => known_kind(holds)?,
            _ if !there => return Err(absent(name)),
            _ => {}
        }
    }
    let next = changed(front, change).ok_or_else(|| refused("the change does not apply"))?;
    if next == front {
        return Err(refusal(ChangeBlock::AlreadySo, "it already says that"));
    }
    Ok(next)
}

/// What the file says of what the change touches: while it says the same, the change stands.
fn target(front: &str, change: &PropertyChange) -> String {
    let said = match change {
        PropertyChange::Connect { with, .. } | PropertyChange::Disconnect { with } => {
            let found = read_connections(front)
                .into_iter()
                .find(|one| one.with == *with);
            serde_json::to_string(&found.map(|one| views::connection(&one)))
        }
        PropertyChange::Label { .. } => serde_json::to_string(&views::label(&read_label(front))),
        other => {
            let found = name_in(other).and_then(|name| property_named(front, name));
            serde_json::to_string(&found.map(|one| views::property(&one)))
        }
    };
    said.unwrap_or_default()
}

/// Every word a value or a change holds, whatever the field: what it says, who and of whom, where from,
/// what is believed and what is to come. Any of them may refer to a root or to a part.
pub(crate) fn said_in(value: &impl serde::Serialize) -> Vec<String> {
    let mut found = Vec::new();
    strings(&serde_json::to_value(value).unwrap_or_default(), &mut found);
    found
}

fn strings(data: &serde_json::Value, found: &mut Vec<String>) {
    match data {
        serde_json::Value::String(text) => found.push(text.clone()),
        serde_json::Value::Array(items) => items.iter().for_each(|item| strings(item, found)),
        serde_json::Value::Object(fields) => {
            fields.values().for_each(|field| strings(field, found));
        }
        _ => {}
    }
}

/// Everything held by the values the change would write over or take away.
fn taken(front: &str, change: &PropertyChange) -> Vec<String> {
    let values = |name: &str| {
        property_named(front, name).map_or_else(Vec::new, |one| views::property(&one).values)
    };
    let found: Vec<PropertyValueView> = match change {
        PropertyChange::Put { name, value } => values(name)
            .into_iter()
            .filter(|one| (&one.who, &one.of, &one.since) == (&value.who, &value.of, &value.since))
            .collect(),
        PropertyChange::Replace { name, index, .. }
        | PropertyChange::RemoveValue { name, index } => {
            values(name).into_iter().skip(*index).take(1).collect()
        }
        PropertyChange::Remove { name } => values(name),
        _ => Vec::new(),
    };
    found.iter().flat_map(said_in).collect()
}

/// The words the change would put something else in the place of.
fn replaced(front: &str, change: &PropertyChange) -> Option<Vec<String>> {
    let values = |name: &str| {
        property_named(front, name).map_or_else(Vec::new, |one| views::property(&one).values)
    };
    let found = match change {
        PropertyChange::Put { name, value } => values(name)
            .into_iter()
            .find(|one| (&one.who, &one.of, &one.since) == (&value.who, &value.of, &value.since))
            .map(|one| one.words),
        PropertyChange::Replace { name, index, .. }
        | PropertyChange::RemoveValue { name, index } => {
            values(name).into_iter().nth(*index).map(|one| one.words)
        }
        PropertyChange::Rename { name, .. } => Some(vec![name.clone()]),
        PropertyChange::Options { name, .. } => property_named(front, name).map(|one| one.options),
        PropertyChange::Remove { name } => {
            Some(values(name).into_iter().flat_map(|one| one.words).collect())
        }
        other => labelled(front, other).map(|label| vec![label]),
    };
    found.filter(|words| !words.is_empty())
}

/// The label a connection or a relationship says now from the branch the change speaks of.
fn labelled(front: &str, change: &PropertyChange) -> Option<String> {
    let (labels, since) = match change {
        PropertyChange::Connect { with, since, .. } => {
            let found = read_connections(front)
                .into_iter()
                .find(|one| one.with == *with)?;
            (views::connection(&found).labels, since.clone())
        }
        PropertyChange::Disconnect { with } => {
            let found = read_connections(front)
                .into_iter()
                .find(|one| one.with == *with)?;
            (views::connection(&found).labels, None)
        }
        PropertyChange::Label { since, .. } => (views::label(&read_label(front)), since.clone()),
        _ => return None,
    };
    let at = labels.iter().position(|label| label.since == since);
    let fallback = matches!(change, PropertyChange::Disconnect { .. }).then_some(0);
    at.or(fallback)
        .and_then(|at| labels.get(at))
        .map(|label| label.value.clone())
}
