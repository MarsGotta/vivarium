//! A writer that only knows the old fields, on a root in the new format: it edits the old view, and
//! what it changed there is carried to the properties, connections and label. History, sources and
//! every key the writer never saw stay.

use std::borrow::Cow;

use super::legacy::{LINKS, OWN_FIELDS, OldField, OldShape, values_of};
use super::project::old_view;
use super::{
    Holds, LABEL, Labelled, Property, PropertyValue, add_property, connect, disconnect, latest,
    mark_new, properties_of, put_label, put_value, read_connections, read_label, remove_property,
    remove_value, replace_value, same_property,
};
use crate::front::front_data::key;
use crate::front::front_data::{Data, read_front, remove, set};

/// Runs `edit` on a front matter as whoever only knows the old fields sees it, and gives the front
/// matter with those changes made. A root in the old format is edited directly.
#[must_use]
pub fn edit_old(
    front: &str,
    fields: &[OldField],
    edit: impl FnOnce(&str) -> Option<String>,
) -> Option<String> {
    let view = old_view(front, fields, None);
    let edited = edit(&view)?;
    if matches!(view, Cow::Borrowed(_)) {
        return Some(edited);
    }
    if edited == *view {
        return Some(front.to_owned());
    }
    carry(front, fields, &view, &edited).map(|next| mark_new(&next))
}

fn carry(front: &str, fields: &[OldField], view: &str, edited: &str) -> Option<String> {
    let (Data::Map(before), Data::Map(after)) = (read_front(view)?, read_front(edited)?) else {
        return None;
    };
    let gone = before
        .iter()
        .filter(|(name, _)| !after.iter().any(|(other, _)| other == name));
    let changes = after
        .iter()
        .filter(|(name, value)| !before.iter().any(|(n, v)| n == name && v == value))
        .map(|(name, value)| (name, Some(value)))
        .chain(gone.map(|(name, _)| (name, None)));
    let old = Data::Map(before.clone());
    let mut next = front.to_owned();
    for (name, value) in changes {
        next = carry_key(&next, fields, name, old.get(name), value)?;
    }
    Some(next)
}

fn carry_key(
    front: &str,
    fields: &[OldField],
    name: &str,
    before: Option<&Data>,
    after: Option<&Data>,
) -> Option<String> {
    if let Some(field) = fields.iter().find(|field| field.key == name)
        && read_front(front)?.get(name).is_none()
    {
        return carry_field(front, field, fields, before, after);
    }
    match name {
        OWN_FIELDS => carry_own(front, before, after),
        LINKS => carry_links(front, before, after),
        LABEL => carry_label(front, after),
        _ => match after {
            Some(value) => set(front, &[key(name)], value),
            None => remove(front, &[key(name)]),
        },
    }
}

fn found(front: &str, name: &str) -> Option<Property> {
    properties_of(&read_front(front)?)
        .into_iter()
        .find(|one| same_property(&one.name, name))
}

/// The name a field goes under here: the one the root already has, whichever kit or the author named it.
fn name_in(front: &str, field: &OldField, fields: &[OldField]) -> String {
    let named = fields
        .iter()
        .filter(|one| one.key == field.key)
        .find(|one| found(front, &one.name).is_some());
    if let Some(one) = named {
        return one.name.clone();
    }
    let knowing = (field.holds == Holds::WhoKnows)
        .then(|| {
            properties_of(&read_front(front)?)
                .into_iter()
                .find(|one| one.holds == Holds::WhoKnows)
        })
        .flatten();
    knowing.map_or_else(|| field.name.clone(), |one| one.name)
}

/// The position of the value in force at the end of the telling.
fn last_index(values: &[PropertyValue]) -> Option<usize> {
    let held = latest(values, |_| None);
    let now = held.first()?.now;
    values.iter().position(|one| std::ptr::eq(one, now))
}

/// A field that says one thing changes the last thing said; what held before stays.
fn say(front: &str, name: &str, holds: &Holds, value: Option<&Data>) -> Option<String> {
    let property = found(front, name);
    let index = property.as_ref().and_then(|one| last_index(&one.values));
    let empty = value.is_none_or(|value| value.words().iter().all(String::is_empty));
    match (property, index, value) {
        (Some(_), Some(index), _) if empty => remove_value(front, name, index),
        _ if empty => Some(front.to_owned()),
        (Some(property), Some(index), Some(value)) => {
            let mut changed = property.values[index].clone();
            changed.value = value.clone();
            replace_value(front, name, index, &changed)
        }
        (property, _, Some(value)) => {
            let added = match property {
                Some(_) => front.to_owned(),
                None => add_property(front, name, holds)?,
            };
            put_value(&added, name, &PropertyValue::of_data(value.clone()))
        }
        (_, _, None) => Some(front.to_owned()),
    }
}

fn carry_field(
    front: &str,
    field: &OldField,
    fields: &[OldField],
    before: Option<&Data>,
    after: Option<&Data>,
) -> Option<String> {
    let name = name_in(front, field, fields);
    if matches!(field.shape, OldShape::Words | OldShape::Members) {
        return say(front, &name, &field.holds, after);
    }
    let read = |data: Option<&Data>| match data {
        Some(data) => values_of(data, field.shape),
        None => Some(Vec::new()),
    };
    carry_rows(front, &name, &field.holds, &read(before)?, &read(after)?)
}

fn same_line(a: &PropertyValue, b: &PropertyValue) -> bool {
    (&a.who, &a.of, &a.since) == (&b.who, &b.of, &b.since)
}

/// The lines of a list that are gone are taken out, and the new or changed ones are said. A line
/// that only moved to another branch keeps its place and what else it holds.
fn carry_rows(
    front: &str,
    name: &str,
    holds: &Holds,
    before: &[PropertyValue],
    after: &[PropertyValue],
) -> Option<String> {
    let mut gone: Vec<&PropertyValue> = before
        .iter()
        .filter(|old| !after.iter().any(|new| same_line(old, new)))
        .collect();
    let mut next = front.to_owned();
    for new in after.iter().filter(|new| !before.contains(new)) {
        let moved = gone
            .iter()
            .position(|old| (&old.who, &old.of) == (&new.who, &new.of))
            .map(|at| gone.remove(at));
        next = say_row(&next, name, holds, moved.unwrap_or(new), new)?;
    }
    for old in gone {
        if let Some(index) = line_of(&next, name, old) {
            next = remove_value(&next, name, index)?;
        }
    }
    Some(next)
}

fn line_of(front: &str, name: &str, line: &PropertyValue) -> Option<usize> {
    found(front, name)?
        .values
        .iter()
        .position(|one| same_line(one, line))
}

/// Writes `new` over the line `old` when the root has it, and adds it otherwise.
fn say_row(
    front: &str,
    name: &str,
    holds: &Holds,
    old: &PropertyValue,
    new: &PropertyValue,
) -> Option<String> {
    let front = match found(front, name) {
        Some(_) => front.to_owned(),
        None => add_property(front, name, holds)?,
    };
    let Some(index) = line_of(&front, name, old) else {
        return put_value(&front, name, new);
    };
    let mut kept = found(&front, name)?.values[index].clone();
    kept.value = new.value.clone();
    kept.since = new.since.clone();
    kept.extra.retain(|(column, _)| column != "certainty");
    replace_value(&front, name, index, &kept)
}

fn rows(data: Option<&Data>, label: &str, value: &str) -> Vec<(String, Option<Data>)> {
    data.map_or(&[][..], Data::items)
        .iter()
        .filter_map(|item| {
            Some((
                item.get(label).and_then(Data::word)?,
                item.get(value).cloned(),
            ))
        })
        .collect()
}

fn carry_own(front: &str, before: Option<&Data>, after: Option<&Data>) -> Option<String> {
    let before = rows(before, "label", "value");
    let after = rows(after, "label", "value");
    let mut next = front.to_owned();
    for (label, _) in before
        .iter()
        .filter(|(l, _)| !after.iter().any(|(a, _)| a == l))
    {
        next = remove_property(&next, label)?;
    }
    for (label, value) in after.iter().filter(|row| !before.contains(row)) {
        next = say(&next, label, &Holds::Text, value.as_ref())?;
    }
    Some(next)
}

fn carry_label(front: &str, after: Option<&Data>) -> Option<String> {
    let Some(words) = after.and_then(Data::word) else {
        return remove(front, &[key(LABEL)]);
    };
    let labels = read_label(front);
    let since = latest(&labels, |_| None)
        .first()
        .and_then(|held| held.now.since.clone());
    put_label(
        front,
        &Labelled {
            value: words,
            since,
        },
    )
}

fn carry_links(front: &str, before: Option<&Data>, after: Option<&Data>) -> Option<String> {
    let before = rows(before, "to", "label");
    let after = rows(after, "to", "label");
    let mut next = front.to_owned();
    for (to, _) in before
        .iter()
        .filter(|(t, _)| !after.iter().any(|(a, _)| a == t))
    {
        next = disconnect(&next, to)?;
    }
    for (to, label) in after.iter().filter(|row| !before.contains(row)) {
        let since = read_connections(&next)
            .iter()
            .find(|one| one.with == *to)
            .and_then(|one| {
                latest(&one.labels, |_| None)
                    .first()
                    .map(|h| h.now.since.clone())
            })
            .flatten();
        let value = label.as_ref().and_then(Data::word).unwrap_or_default();
        next = connect(&next, to, &Labelled { value, since })?;
    }
    Some(next)
}
