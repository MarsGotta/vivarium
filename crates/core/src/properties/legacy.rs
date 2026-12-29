//! The fixed fields of before, read as properties without writing, and turned into them when the
//! root is saved. Which field answers to which property comes from the kit, as data. What cannot be
//! turned stays under its old key.

use super::{
    CONNECTIONS, Data, Holds, LABEL, Property, PropertyValue, add_property, connect, loose,
    properties_of, put_value, read_connections, read_front, remove, same_property, set,
};
use crate::front_data::key;

/// The labels the author gave her own fields, before properties.
pub(super) const OWN_FIELDS: &str = "x-vivarium-fields";
/// The labelled links a root started, before connections.
pub(super) const LINKS: &str = "x-vivarium-links";
const ALWAYS: &str = "always";
const SUSPECTS: &str = "suspects";

/// How an old field is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OldShape {
    /// A word, a sentence or a list of them.
    Words,
    /// `{who, since, certainty}` for each one that knows.
    Knowers,
    /// The paths of those who do not.
    Unaware,
    /// The paths of the members of a relationship.
    Members,
    /// `{who, since, alias}`: the names only some use.
    Uses,
}

/// One old field and the property it becomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldField {
    /// The key at the top of the front matter.
    pub key: String,
    /// The property's name.
    pub name: String,
    /// What the property holds.
    pub holds: Holds,
    /// How the field is written.
    pub shape: OldShape,
}

/// A root turned to the new format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Converted {
    /// The front matter.
    pub front: String,
    /// The old keys that could not be turned and stay as they were.
    pub kept: Vec<String>,
}

/// Whether the front matter still says something the old way.
#[must_use]
pub fn has_old_fields(front: &str, fields: &[OldField]) -> bool {
    read_front(front).is_some_and(|data| {
        fields
            .iter()
            .map(|field| field.key.as_str())
            .chain([OWN_FIELDS, LINKS])
            .any(|name| data.get(name).is_some())
            || data
                .get(LABEL)
                .is_some_and(|label| matches!(label, Data::Text(_)))
    })
}

fn text_of(data: &Data, name: &str) -> Option<String> {
    data.get(name).and_then(Data::word)
}

fn knower(item: &Data) -> Option<PropertyValue> {
    let Data::Map(entries) = item else {
        return None;
    };
    let certainty = text_of(item, "certainty");
    let suspects = certainty.as_deref().map(str::trim) == Some(SUSPECTS);
    Some(PropertyValue {
        who: Some(text_of(item, "who")?),
        since: text_of(item, "since").filter(|since| since != ALWAYS),
        extra: entries
            .iter()
            .filter(|(name, _)| !matches!(name.as_str(), "who" | "since"))
            .filter(|(name, _)| name != "certainty" || !suspects)
            .cloned()
            .collect(),
        ..PropertyValue::of_words(if suspects { SUSPECTS } else { "knows" })
    })
}

fn usage(item: &Data) -> Option<PropertyValue> {
    let Data::Map(entries) = item else {
        return None;
    };
    Some(PropertyValue {
        of: Some(text_of(item, "who")?),
        since: text_of(item, "since").filter(|since| since != ALWAYS),
        extra: entries
            .iter()
            .filter(|(name, _)| !matches!(name.as_str(), "who" | "since" | "alias"))
            .cloned()
            .collect(),
        ..PropertyValue::of_words(&text_of(item, "alias")?)
    })
}

/// A scalar or a list of scalars with something in it.
fn scalars(data: &Data) -> Option<Vec<Data>> {
    let scalar = |item: &Data| !matches!(item, Data::List(_) | Data::Map(_));
    match data {
        Data::List(items) => items.iter().all(scalar).then(|| items.clone()),
        Data::Map(_) => None,
        Data::Null => Some(Vec::new()),
        Data::Text(text) if text.is_empty() => Some(Vec::new()),
        one => Some(vec![one.clone()]),
    }
}

/// What an old field says, as values. None when it is written in a way that cannot be turned.
pub(super) fn values_of(data: &Data, shape: OldShape) -> Option<Vec<PropertyValue>> {
    let records = |read: fn(&Data) -> Option<PropertyValue>| match data {
        Data::List(items) => items.iter().map(read).collect(),
        Data::Null => Some(Vec::new()),
        _ => None,
    };
    match shape {
        OldShape::Knowers => records(knower),
        OldShape::Uses => records(usage),
        OldShape::Unaware => Some(
            scalars(data)?
                .iter()
                .filter_map(Data::word)
                .map(|who| PropertyValue {
                    who: Some(who),
                    ..PropertyValue::of_words("not-yet")
                })
                .collect(),
        ),
        OldShape::Members | OldShape::Words => {
            let mut found = scalars(data)?;
            let value = match data {
                _ if found.is_empty() => return Some(Vec::new()),
                Data::List(_) => Data::List(found),
                _ => found.remove(0),
            };
            Some(vec![PropertyValue::of_data(value)])
        }
    }
}

fn holds_of(field: &OldField, values: &[PropertyValue]) -> Holds {
    let listed = values.iter().any(|one| matches!(one.value, Data::List(_)));
    match field.holds {
        Holds::Text if listed => Holds::List,
        ref holds => holds.clone(),
    }
}

/// Puts the values in the property, unless the root already says something else for the same one.
fn add(front: &str, name: &str, holds: &Holds, values: &[PropertyValue]) -> Option<String> {
    let mut next = front.to_owned();
    for value in values {
        let found = read_front(&next).map(|data| properties_of(&data))?;
        let property = found.iter().find(|one| same_property(&one.name, name));
        let clash = property.is_some_and(|property| {
            property.values.iter().any(|old| {
                (&old.who, &old.of, &old.since) == (&value.who, &value.of, &value.since)
                    && old.value != value.value
            })
        });
        if clash {
            return None;
        }
        if property.is_none() {
            next = add_property(&next, name, holds)?;
        }
        next = put_value(&next, name, value)?;
    }
    Some(next)
}

fn convert_field(front: &str, data: &Data, field: &OldField) -> Option<String> {
    let values = values_of(data.get(&field.key)?, field.shape)?;
    let next = add(front, &field.name, &holds_of(field, &values), &values)?;
    remove(&next, &[key(&field.key)])
}

fn convert_own(front: &str, data: &Data) -> Option<String> {
    let items: &[Data] = match data.get(OWN_FIELDS)? {
        Data::List(items) => items,
        // The key with nothing under it says nothing, as for every other old field.
        Data::Null => &[],
        _ => return None,
    };
    let mut next = front.to_owned();
    for item in items {
        next = add_own(&next, item)?;
    }
    remove(&next, &[key(OWN_FIELDS)])
}

/// Whether a mapping holds nothing but these columns.
fn only_columns(item: &Data, columns: [&str; 2]) -> bool {
    matches!(item, Data::Map(entries)
        if entries.iter().all(|(column, _)| columns.contains(&column.as_str())))
}

/// One of the author's own fields, as a property of text.
fn add_own(front: &str, item: &Data) -> Option<String> {
    let name = text_of(item, "label").filter(|name| !name.trim().is_empty())?;
    let values = values_of(item.get("value").unwrap_or(&Data::Null), OldShape::Words)?;
    if !only_columns(item, ["label", "value"]) {
        return None;
    }
    let next = add(front, name.trim(), &Holds::Text, &values)?;
    if values.is_empty() && !properties_named(&next, &name) {
        return add_property(&next, &name, &Holds::Text);
    }
    Some(next)
}

fn properties_named(front: &str, name: &str) -> bool {
    read_front(front).is_some_and(|data| {
        properties_of(&data)
            .iter()
            .any(|one| same_property(&one.name, name))
    })
}

fn convert_links(front: &str, data: &Data) -> Option<String> {
    let Data::List(items) = data.get(LINKS)? else {
        return None;
    };
    let mut next = front.to_owned();
    for item in items {
        if !only_columns(item, ["to", "label"]) {
            return None;
        }
        let with = text_of(item, "to")?;
        let label = text_of(item, "label").filter(|label| !label.is_empty());
        next = match label {
            Some(value) => connect(&next, &with, &super::Labelled { value, since: None })?,
            None => plain_connection(&next, &with)?,
        };
    }
    remove(&next, &[key(LINKS)])
}

/// A connection with no label yet.
fn plain_connection(front: &str, with: &str) -> Option<String> {
    if read_connections(front).iter().any(|one| one.with == with) {
        return Some(front.to_owned());
    }
    let item = Data::Map(vec![("with".to_owned(), Data::text(with))]);
    crate::front_data::push(front, &[key(CONNECTIONS)], &item)
}

/// Turns every old field of a root into what replaces it, one key at a time: a key that cannot be
/// turned stays as it was and is reported.
#[must_use]
pub fn convert_root(front: &str, fields: &[OldField]) -> Converted {
    let mut done = Converted {
        front: front.to_owned(),
        kept: Vec::new(),
    };
    let Some(data) = read_front(front) else {
        return done;
    };
    let step = |done: &mut Converted, name: &str, turned: Option<String>| match turned {
        Some(next) => done.front = keep_comments(&done.front, &next, name),
        None => done.kept.push(name.to_owned()),
    };
    for field in fields {
        if data.get(&field.key).is_some() {
            let turned = convert_field(&done.front, &data, field);
            step(&mut done, &field.key, turned);
        }
    }
    if data.get(OWN_FIELDS).is_some() {
        let turned = convert_own(&done.front, &data);
        step(&mut done, OWN_FIELDS, turned);
    }
    if data.get(LINKS).is_some() {
        let turned = convert_links(&done.front, &data);
        step(&mut done, LINKS, turned);
    }
    if let Some(Data::Text(words)) = data.get(LABEL) {
        let label = Data::List(vec![Data::Map(vec![(
            "value".to_owned(),
            Data::text(words),
        )])]);
        let turned = set(&done.front, &[key(LABEL)], &label);
        step(&mut done, LABEL, turned);
    }
    if done.front != front {
        done.front = super::mark_new(&done.front);
    }
    done
}

/// The comment at the end of a line, outside its quotes.
fn comment(line: &str) -> Option<&str> {
    let mut quote = None;
    let mut before = ' ';
    for (at, c) in line.char_indices() {
        match quote {
            Some(open) if c == open => quote = None,
            None if matches!(c, '"' | '\'') && " [{,:-".contains(before) => quote = Some(c),
            None if c == '#' && before == ' ' => return Some(&line[at..]),
            _ => {}
        }
        before = c;
    }
    None
}

/// A comment that sat at the end of a line that is gone is kept on a line of its own.
fn keep_comments(before: &str, after: &str, gone: &str) -> String {
    let mut inside = false;
    let mut lost = Vec::new();
    for line in before.lines().skip(1) {
        if !line.starts_with([' ', '\t', '-', '#']) && !line.is_empty() {
            inside = line.trim_start_matches(['"', '\'']).starts_with(gone);
        }
        if let Some(words) = comment(line).filter(|_| inside && !line.trim_start().starts_with('#'))
            && !after.contains(words)
        {
            lost.push(words.trim_end());
        }
    }
    let end = after.trim_end_matches(['\r', '\n']).rfind('\n');
    match end {
        Some(end) if !lost.is_empty() => {
            let eol = crate::frontmatter::eol_of(after);
            let added: String = lost.iter().map(|words| format!("{words}{eol}")).collect();
            format!("{}{added}{}", &after[..=end], &after[end + 1..])
        }
        _ => after.to_owned(),
    }
}

/// The properties of a root, the new ones and what the old fields say, without writing anything.
#[must_use]
pub fn root_properties(front: &str, fields: &[OldField]) -> Vec<Property> {
    let Some(data) = read_front(&convert_root(front, fields).front) else {
        return Vec::new();
    };
    let mut found = properties_of(&data);
    // Of two of one name (she wrote it twice by hand) the first is the one that is used.
    let mut names = Vec::new();
    found.retain(|one| {
        let name = loose(&one.name);
        let fresh = !names.contains(&name);
        names.push(name);
        fresh
    });
    found
}
