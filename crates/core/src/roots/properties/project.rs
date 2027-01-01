//! A root in the new format seen as the old fields, for whatever reads them: the map, who knows
//! what, the chapter's knowledge and the rest. The result is only read, never written.

use std::borrow::Cow;

use super::legacy::{LINKS, OWN_FIELDS, OldField, OldShape};
use super::{
    CONNECTIONS, Holds, LABEL, PROPERTIES, Property, PropertyValue, holding, latest, properties_of,
    read_connections, read_label, same_property,
};
use crate::front::front_data::write_front;
use crate::front::front_data::{Data, read_front};

/// Where the reader stands: the position of each `since`, and the branch asked about.
pub struct Moment<'a> {
    /// The position in the telling of the branch a `since` names.
    pub position: &'a dyn Fn(&str) -> Option<usize>,
    /// The position of the branch asked about.
    pub branch: usize,
}

/// The value in force of a property that says one thing.
fn now<'a>(values: &'a [PropertyValue], moment: Option<&Moment<'_>>) -> Option<&'a PropertyValue> {
    let held = match moment {
        Some(moment) => holding(values, moment.branch, moment.position),
        None => latest(values, |_| None),
    };
    held.first().map(|one| one.now)
}

fn entry(pairs: &[(&str, Option<String>)]) -> Data {
    Data::Map(
        pairs
            .iter()
            .filter_map(|(name, value)| Some(((*name).to_owned(), Data::text(value.as_deref()?))))
            .collect(),
    )
}

fn list_of(words: &[String]) -> Data {
    Data::List(words.iter().map(|word| Data::text(word)).collect())
}

/// The old lists say «from the start» in words; a value with no `since` holds from the start.
fn since_said(value: &PropertyValue) -> Option<String> {
    value.since.clone().or_else(|| Some("always".to_owned()))
}

fn knows(value: &PropertyValue) -> bool {
    value
        .words()
        .first()
        .is_some_and(|word| word == "knows" || word == "suspects")
}

/// What an old field would say for this property. Lists of who knows keep every `since`: whoever
/// reads them asks about the moment itself.
fn old_value(property: &Property, shape: OldShape, moment: Option<&Moment<'_>>) -> Option<Data> {
    let values = &property.values;
    let list = |items: Vec<Data>| (!items.is_empty()).then_some(Data::List(items));
    match shape {
        OldShape::Words => now(values, moment).map(|one| one.value.clone()),
        OldShape::Members => now(values, moment)
            .map(|one| Data::List(one.words().iter().map(|word| Data::text(word)).collect())),
        OldShape::Knowers => list(
            values
                .iter()
                .filter(|one| knows(one))
                .map(|one| {
                    let suspects = one.words().first().is_some_and(|word| word == "suspects");
                    entry(&[
                        ("who", one.who.clone()),
                        ("since", since_said(one)),
                        ("certainty", suspects.then(|| "suspects".to_owned())),
                    ])
                })
                .collect(),
        ),
        OldShape::Unaware => list(
            values
                .iter()
                .filter(|one| !knows(one))
                .filter_map(|one| one.who.as_ref())
                .filter(|who| {
                    !values
                        .iter()
                        .any(|one| one.who.as_ref() == Some(who) && knows(one))
                })
                .map(|who| Data::text(who))
                .collect(),
        ),
        OldShape::Uses => list(
            values
                .iter()
                .map(|one| {
                    entry(&[
                        ("who", one.of.clone()),
                        ("since", since_said(one)),
                        ("alias", one.words().first().cloned()),
                    ])
                })
                .collect(),
        ),
    }
}

/// The old fields a property answers for: those of its name. One that says who knows the root is read
/// as such whatever it is called, since that is told by what it holds.
fn answering<'a>(property: &Property, fields: &'a [OldField]) -> Vec<&'a OldField> {
    let named: Vec<&OldField> = fields
        .iter()
        .filter(|field| same_property(&field.name, &property.name))
        .collect();
    if !named.is_empty() || property.holds != Holds::WhoKnows {
        return named;
    }
    let mut knowing: Vec<&OldField> = Vec::new();
    for field in fields.iter().filter(|field| field.holds == Holds::WhoKnows) {
        if !knowing.iter().any(|one| one.key == field.key) {
            knowing.push(field);
        }
    }
    knowing
}

/// The properties under their old keys; those that answer to none go with the author's own.
fn old_entries(
    properties: &[Property],
    fields: &[OldField],
    moment: Option<&Moment<'_>>,
) -> Vec<(String, Data)> {
    let mut entries = Vec::new();
    let mut own = Vec::new();
    for property in properties {
        let answers = answering(property, fields);
        for field in &answers {
            if let Some(value) = old_value(property, field.shape, moment) {
                entries.push((field.key.clone(), value));
            }
        }
        if answers.is_empty()
            && let Some(one) = now(&property.values, moment)
        {
            if property.holds == Holds::Root {
                entries.push((property.name.clone(), list_of(&one.words())));
                continue;
            }
            own.push(entry(&[
                ("label", Some(property.name.clone())),
                ("value", Some(one.words().join(" · "))),
            ]));
        }
    }
    if !own.is_empty() {
        entries.push((OWN_FIELDS.to_owned(), Data::List(own)));
    }
    entries
}

fn links(front: &str, moment: Option<&Moment<'_>>) -> Option<Data> {
    let rows: Vec<Data> = read_connections(front)
        .iter()
        .map(|connection| {
            let labels = &connection.labels;
            let held = match moment {
                Some(moment) => holding(labels, moment.branch, moment.position),
                None => latest(labels, |_| None),
            };
            entry(&[
                ("to", Some(connection.with.clone())),
                ("label", held.first().map(|one| one.now.value.clone())),
            ])
        })
        .collect();
    (!rows.is_empty()).then_some(Data::List(rows))
}

/// The front matter with its properties, connections and dated label said the old way. One with
/// none of them is given back as it is. `moment` is where the reader stands; without it, the last
/// thing said.
#[must_use]
pub fn old_view<'a>(
    front: &'a str,
    fields: &[OldField],
    moment: Option<&Moment<'_>>,
) -> Cow<'a, str> {
    let Some(Data::Map(entries)) = read_front(front) else {
        return Cow::Borrowed(front);
    };
    let new_format = entries.iter().any(|(name, value)| {
        name == PROPERTIES || name == CONNECTIONS || name == LABEL && matches!(value, Data::List(_))
    });
    if !new_format {
        return Cow::Borrowed(front);
    }
    let mut kept: Vec<(String, Data)> = entries
        .iter()
        .filter(|(name, _)| ![PROPERTIES, CONNECTIONS, LABEL].contains(&name.as_str()))
        .cloned()
        .collect();
    let data = Data::Map(entries);
    let mut added = old_entries(&properties_of(&data), fields, moment);
    let labels = read_label(front);
    let label = match moment {
        Some(moment) => holding(&labels, moment.branch, moment.position),
        None => latest(&labels, |_| None),
    };
    added.extend(
        label
            .first()
            .map(|one| (LABEL.to_owned(), Data::text(&one.now.value))),
    );
    added.extend(links(front, moment).map(|links| (LINKS.to_owned(), links)));
    for (name, value) in added {
        match kept.iter_mut().find(|(found, _)| *found == name) {
            // A key that could not be turned and a property of the same name: both are read.
            Some((_, Data::List(old))) => old.extend(value.items().iter().cloned()),
            Some(_) => {}
            None => kept.push((name, value)),
        }
    }
    Cow::Owned(write_front(&kept))
}
