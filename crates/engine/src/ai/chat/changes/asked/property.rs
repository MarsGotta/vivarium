//! What a model asks of the properties and connections of roots.

use serde::Deserialize;
use vivarium_core::{Holds, READER, loose};

use super::{Named, needed, properties_at};
use crate::ai::named::Kind;
use crate::property_views::{self as views, PropertyChange, PropertyValueView};
use crate::proposed_changes::{ProposedChange, said_in};
use crate::roots;

/// The properties added earlier in the same call: root, name and what each holds.
pub(super) type Added = Vec<(String, String, String)>;

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum PropertyAction {
    Add,
    Put,
    Replace,
    RemoveValue,
    Rename,
    Options,
    Remove,
    Connect,
    Disconnect,
    Label,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PropertyAsked {
    /// The root, by id or name.
    root: String,
    action: PropertyAction,
    /// The property's name, as `read_root` shows it.
    name: Option<String>,
    /// For add: text, list, option, root, moment, who-knows or text-per-root.
    holds: Option<String>,
    /// For put and replace: the value, several for a list or for roots; for knows: knows, suspects or
    /// not-yet.
    words: Option<Vec<String>>,
    /// The part the value or label holds from, by id or number; omit for since always.
    since: Option<String>,
    /// For a text per root: of which root.
    of: Option<String>,
    /// For knows: which root, or reader.
    who: Option<String>,
    /// For replace and `remove_value`: the words the value says now.
    old_words: Option<Vec<String>>,
    /// And the part it holds from now.
    old_since: Option<String>,
    /// For options.
    options: Option<Vec<String>>,
    /// For rename.
    to: Option<String>,
    /// For connect and disconnect: the other root.
    with: Option<String>,
    /// For connect and label.
    label: Option<String>,
}

pub(super) fn property(
    named: &Named<'_>,
    added: &mut Added,
    one: PropertyAsked,
) -> Result<ProposedChange, String> {
    let root = named.root(&one.root)?;
    named.shown(&root)?;
    let change = changed(named, added, &root, one)?;
    if let PropertyChange::Add { name, holds } = &change {
        added.push((root.clone(), loose(name), holds.clone()));
    }
    Ok(ProposedChange::Property {
        root,
        change: Box::new(change),
    })
}

fn changed(
    named: &Named<'_>,
    added: &Added,
    root: &str,
    one: PropertyAsked,
) -> Result<PropertyChange, String> {
    match one.action {
        PropertyAction::Put | PropertyAction::Replace | PropertyAction::RemoveValue => {
            valued(named, added, root, one)
        }
        PropertyAction::Connect | PropertyAction::Disconnect | PropertyAction::Label => {
            linked(named, root, one)
        }
        _ => shaped(one),
    }
}

/// A change to what a page holds rather than to what it says.
fn shaped(one: PropertyAsked) -> Result<PropertyChange, String> {
    let name = needed(one.name, "name")?;
    Ok(match one.action {
        PropertyAction::Add => PropertyChange::Add {
            name,
            holds: needed(one.holds, "holds")?,
        },
        PropertyAction::Rename => PropertyChange::Rename {
            name,
            to: needed(one.to, "to")?,
        },
        PropertyAction::Options => PropertyChange::Options {
            name,
            options: needed(one.options, "options")?,
        },
        _ => PropertyChange::Remove { name },
    })
}

fn linked(named: &Named<'_>, root: &str, one: PropertyAsked) -> Result<PropertyChange, String> {
    let since = one
        .since
        .map(|part| named.reference(root, &part, Kind::Part))
        .transpose()?;
    let with = |with: Option<String>| named.reference(root, &needed(with, "with")?, Kind::Root);
    Ok(match one.action {
        PropertyAction::Connect => PropertyChange::Connect {
            with: with(one.with)?,
            label: needed(one.label, "label")?,
            since,
        },
        PropertyAction::Disconnect => PropertyChange::Disconnect {
            with: with(one.with)?,
        },
        _ => PropertyChange::Label {
            label: needed(one.label, "label")?,
            since,
        },
    })
}

/// A change to the values of a property: what they are said with depends on what it holds.
fn valued(
    named: &Named<'_>,
    added: &Added,
    root: &str,
    one: PropertyAsked,
) -> Result<PropertyChange, String> {
    let name = needed(one.name.clone(), "name")?;
    let holds = holds_of(named, added, (root, &name))?;
    let action = one.action;
    if action == PropertyAction::Put {
        let value = value(named, root, &holds, one)?;
        return Ok(PropertyChange::Put { name, value });
    }
    let index = place(named, (root, &name, &holds), &one)?;
    Ok(if action == PropertyAction::RemoveValue {
        PropertyChange::RemoveValue { name, index }
    } else {
        let value = value(named, root, &holds, one)?;
        PropertyChange::Replace { name, index, value }
    })
}

fn holds_of(named: &Named<'_>, added: &Added, (root, name): (&str, &str)) -> Result<Holds, String> {
    let wanted = loose(name);
    if let Some((_, _, holds)) = added
        .iter()
        .find(|(at, added, _)| at == root && *added == wanted)
    {
        return Ok(Holds::read(holds));
    }
    properties_at(named.work, root)
        .into_iter()
        .find(|one| loose(&one.name) == wanted)
        .map(|one| one.holds)
        .ok_or_else(|| format!("{root} has no property {name}: add it first, in the same call"))
}

/// The words as the file takes them: a root by its reference.
fn written(
    named: &Named<'_>,
    root: &str,
    holds: &Holds,
    words: Vec<String>,
) -> Result<Vec<String>, String> {
    if *holds != Holds::Root {
        return Ok(words);
    }
    words
        .iter()
        .map(|word| named.reference(root, word, Kind::Root))
        .collect()
}

fn value(
    named: &Named<'_>,
    root: &str,
    holds: &Holds,
    one: PropertyAsked,
) -> Result<PropertyValueView, String> {
    let person = |who: &str| {
        if who == READER {
            Ok(who.to_owned())
        } else {
            named.reference(root, who, Kind::Root)
        }
    };
    Ok(PropertyValueView {
        words: written(named, root, holds, needed(one.words, "words")?)?,
        since: one
            .since
            .map(|part| named.reference(root, &part, Kind::Part))
            .transpose()?,
        of: one
            .of
            .map(|of| named.reference(root, &of, Kind::Root))
            .transpose()?,
        who: one.who.as_deref().map(person).transpose()?,
        ..PropertyValueView::default()
    })
}

/// The place of the one value the model means, by what it says now.
fn place(
    named: &Named<'_>,
    (root, name, holds): (&str, &str, &Holds),
    one: &PropertyAsked,
) -> Result<usize, String> {
    let old = one
        .old_words
        .clone()
        .map(|words| written(named, root, holds, words))
        .transpose()?;
    let since = one
        .old_since
        .as_deref()
        .map(|part| named.reference(root, part, Kind::Part))
        .transpose()?;
    let values = properties_at(named.work, root)
        .iter()
        .find(|property| loose(&property.name) == loose(name))
        .map(|property| views::property(property).values)
        .unwrap_or_default();
    // A value that names someone she keeps back is not one the model has seen.
    let seen = |value: &PropertyValueView| {
        !said_in(value)
            .iter()
            .any(|word| roots::speaks_of_kept(named.work, root, word))
    };
    let found: Vec<usize> = (0..values.len())
        .filter(|&at| seen(&values[at]))
        .filter(|&at| old.as_ref().is_none_or(|old| *old == values[at].words))
        .filter(|&at| since.is_none() || values[at].since == since)
        .collect();
    match found.as_slice() {
        [at] => Ok(*at),
        [] => Err(format!("no value of {name} says that")),
        _ => Err(format!(
            "several values of {name} fit: give old_words and old_since"
        )),
    }
}
