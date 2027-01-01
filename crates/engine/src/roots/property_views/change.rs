//! One change to a root's header.

use vivarium_core::{
    Data, Holds, Labelled, add_property, connect, disconnect, key, put_value, read_properties,
    remove, remove_property, remove_value, rename_property, set,
};

use crate::roots::page::DESCRIPTION;
use crate::roots::property_views as views;
use crate::roots::property_views::PropertyChange;

pub(crate) fn holds_of(front: &str, name: &str) -> Option<Holds> {
    read_properties(front)
        .into_iter()
        .find(|one| vivarium_core::same_property(&one.name, name))
        .map(|one| one.holds)
}

/// One change applied to a header that already holds properties. None when it cannot be made.
pub(crate) fn changed(front: &str, change: &PropertyChange) -> Option<String> {
    match change {
        PropertyChange::Add { name, holds } => add_property(front, name, &Holds::read(holds)),
        PropertyChange::Put { name, value } => {
            let holds = holds_of(front, name)?;
            put_value(front, name, &views::written(&holds, value))
        }
        PropertyChange::Replace { name, index, value } => {
            let holds = holds_of(front, name)?;
            vivarium_core::replace_value(front, name, *index, &views::written(&holds, value))
        }
        PropertyChange::RemoveValue { name, index } => remove_value(front, name, *index),
        PropertyChange::Rename { name, to } => rename_property(front, name, to),
        PropertyChange::Options { name, options } => {
            vivarium_core::set_options(front, name, options)
        }
        PropertyChange::Remove { name } => remove_property(front, name),
        other => linked(front, other),
    }
}

/// The changes to what a root is connected with and labelled.
pub(crate) fn linked(front: &str, change: &PropertyChange) -> Option<String> {
    let labelled = |value: &str, since: &Option<String>| Labelled {
        value: value.to_owned(),
        since: since.clone(),
    };
    match change {
        PropertyChange::Connect { with, label, since } => {
            connect(front, with, &labelled(label, since))
        }
        PropertyChange::Disconnect { with } => disconnect(front, with),
        PropertyChange::Label { label, since } => {
            vivarium_core::put_label(front, &labelled(label, since))
        }
        _ => None,
    }
}

/// The header with its line said, or without it when there is nothing to say.
pub(crate) fn described(front: &str, words: &str) -> Option<String> {
    if words.is_empty() {
        remove(front, &[key(DESCRIPTION)])
    } else {
        set(front, &[key(DESCRIPTION)], &Data::text(words))
    }
}
