//! Changes to one property or one value.

use super::{Holds, PROPERTIES, PropertyValue, VALUE_KEYS, same_property};
use crate::front::front_data::{Data, Step, at, key, push, read_front, remove, set};

/// Where the property of that name stands in the list.
fn position(front: &str, name: &str) -> Option<usize> {
    read_front(front)?
        .get(PROPERTIES)?
        .items()
        .iter()
        .position(|item| {
            item.get("name")
                .and_then(Data::word)
                .is_some_and(|found| same_property(&found, name))
        })
}

fn path(property: usize, rest: &[Step]) -> Vec<Step> {
    [key(PROPERTIES), at(property)]
        .into_iter()
        .chain(rest.iter().cloned())
        .collect()
}

/// Adds a property with no value yet. None when the root already has one of that name, or its
/// header cannot take it.
/// Whether a property can be added without writing over something that is not a list of them.
fn listed(front: &str) -> bool {
    let found = read_front(front).and_then(|data| data.get(PROPERTIES).cloned());
    matches!(found, None | Some(Data::Null | Data::List(_)))
}

#[must_use]
pub fn add_property(front: &str, name: &str, holds: &Holds) -> Option<String> {
    let name = name.trim();
    if name.is_empty() || position(front, name).is_some() || !listed(front) {
        return None;
    }
    let item = Data::Map(vec![
        ("name".to_owned(), Data::text(name)),
        ("holds".to_owned(), Data::text(holds.word())),
    ]);
    push(front, &[key(PROPERTIES)], &item)
}

/// Takes a property out with everything it says.
#[must_use]
pub fn remove_property(front: &str, name: &str) -> Option<String> {
    match position(front, name) {
        Some(found) => remove(front, &path(found, &[])),
        None => Some(front.to_owned()),
    }
}

/// Gives a property another name. None when the root already has another of that name.
#[must_use]
pub fn rename_property(front: &str, name: &str, to: &str) -> Option<String> {
    let found = position(front, name)?;
    let to = to.trim();
    if to.is_empty() || position(front, to).is_some_and(|other| other != found) {
        return None;
    }
    set(front, &path(found, &[key("name")]), &Data::text(to))
}

/// Says what a property lets choose from; with nothing to choose, the key goes.
#[must_use]
pub fn set_options(front: &str, name: &str, options: &[String]) -> Option<String> {
    let found = position(front, name)?;
    let at = path(found, &[key("options")]);
    let listed: Vec<Data> = options
        .iter()
        .map(|one| one.trim())
        .filter(|one| !one.is_empty())
        .map(Data::text)
        .collect();
    if listed.is_empty() {
        let has = read_front(front).is_some_and(|data| data.at_path(&at).is_some());
        return if has {
            remove(front, &at)
        } else {
            Some(front.to_owned())
        };
    }
    set(front, &at, &Data::List(listed))
}

fn values(front: &str, property: usize) -> Vec<PropertyValue> {
    read_front(front)
        .and_then(|data| {
            data.at_path(&path(property, &[key("values")]))
                .map(|list| list.items().iter().map(PropertyValue::read).collect())
        })
        .unwrap_or_default()
}

/// Says a value: it replaces the one for the same person, root and branch, and otherwise it is
/// added, so what held before is never lost.
#[must_use]
pub fn put_value(front: &str, name: &str, value: &PropertyValue) -> Option<String> {
    let property = position(front, name)?;
    let same = |other: &PropertyValue| {
        (&other.who, &other.of, &other.since) == (&value.who, &value.of, &value.since)
    };
    match values(front, property).iter().position(same) {
        Some(index) => write_value(front, property, index, value),
        None => push(front, &path(property, &[key("values")]), &value.data()),
    }
}

/// Says one value more, though another says the same person and branch: two things that are to
/// come for one person are two values.
#[must_use]
pub(crate) fn append_value(front: &str, name: &str, value: &PropertyValue) -> Option<String> {
    let property = position(front, name)?;
    push(front, &path(property, &[key("values")]), &value.data())
}

/// Changes the value at a position to another, key by key.
#[must_use]
pub fn replace_value(
    front: &str,
    name: &str,
    index: usize,
    value: &PropertyValue,
) -> Option<String> {
    let property = position(front, name)?;
    (index < values(front, property).len())
        .then(|| write_value(front, property, index, value))
        .flatten()
}

fn write_value(
    front: &str,
    property: usize,
    index: usize,
    value: &PropertyValue,
) -> Option<String> {
    let item = path(property, &[key("values"), at(index)]);
    let old = read_front(front)?.at_path(&item)?.clone();
    if !matches!(old, Data::Map(_)) {
        return set(front, &item, &value.data());
    }
    // What was understood of a moment goes with its words: a new value does not keep the old one's.
    let own = VALUE_KEYS.iter().copied().chain(["understood"]);
    let others = value.extra.iter().map(|(name, _)| name.as_str());
    let kept = own.chain(others.filter(|name| *name != "understood"));
    let mut next = front.to_owned();
    for name in kept {
        let inner: Vec<Step> = item.iter().cloned().chain([key(name)]).collect();
        next = write_key(&next, &inner, old.get(name), value.key_data(name))?;
    }
    Some(next)
}

fn write_key(
    front: &str,
    path: &[Step],
    old: Option<&Data>,
    wanted: Option<Data>,
) -> Option<String> {
    match wanted {
        Some(data) if old != Some(&data) => set(front, path, &data),
        None if old.is_some() => remove(front, path),
        _ => Some(front.to_owned()),
    }
}

/// Takes one value out.
#[must_use]
pub fn remove_value(front: &str, name: &str, index: usize) -> Option<String> {
    let property = position(front, name)?;
    remove(front, &path(property, &[key("values"), at(index)]))
}
