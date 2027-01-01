//! Connections between two roots, and the label of a relationship: both are a list of words, each
//! from the branch it holds from.

use super::{CONNECTIONS, LABEL};
use crate::front::front_data::{Data, Step, at, key, push, read_front, remove, set};

/// A label from a branch on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labelled {
    /// The words.
    pub value: String,
    /// The branch they hold from; none means since always.
    pub since: Option<String>,
}

/// A connection a root was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// The path of the other root, as the file writes it.
    pub with: String,
    /// Its labels.
    pub labels: Vec<Labelled>,
}

/// Plain words are one label since always; a list says from where each one holds.
fn labels_of(data: &Data) -> Vec<Labelled> {
    let one = |item: &Data| {
        let value = item
            .get("value")
            .and_then(Data::word)
            .or_else(|| item.word())?;
        Some(Labelled {
            value,
            since: item.get("since").and_then(Data::word),
        })
    };
    match data {
        Data::List(items) => items.iter().filter_map(one).collect(),
        other => one(other).into_iter().collect(),
    }
}

fn label_data(label: &Labelled) -> Data {
    let mut entries = vec![("value".to_owned(), Data::text(&label.value))];
    if let Some(since) = &label.since {
        entries.push(("since".to_owned(), Data::text(since)));
    }
    Data::Map(entries)
}

/// A relationship's label, in either way of writing it.
#[must_use]
pub fn read_label(front: &str) -> Vec<Labelled> {
    read_front(front)
        .and_then(|data| data.get(LABEL).map(labels_of))
        .unwrap_or_default()
}

/// The connections a root was given.
#[must_use]
pub fn read_connections(front: &str) -> Vec<Connection> {
    let Some(data) = read_front(front) else {
        return Vec::new();
    };
    data.get(CONNECTIONS)
        .map_or(&[][..], Data::items)
        .iter()
        .filter_map(|item| {
            Some(Connection {
                with: item.get("with").and_then(Data::word)?,
                labels: item.get("labels").map(labels_of).unwrap_or_default(),
            })
        })
        .collect()
}

/// Puts a label in the list at `path`: it replaces the one from the same branch, or is added. A
/// label written as plain words becomes the first of the list.
fn put(front: &str, path: &[Step], label: &Labelled) -> Option<String> {
    let data = read_front(front)?;
    let old = data.at_path(path);
    let listed = old.map(labels_of).unwrap_or_default();
    let found = listed.iter().position(|one| one.since == label.since);
    if matches!(old, Some(Data::List(_))) {
        return match found {
            Some(index) => {
                let mut value = path.to_vec();
                value.extend([at(index), key("value")]);
                set(front, &value, &Data::text(&label.value))
            }
            None => push(front, path, &label_data(label)),
        };
    }
    let mut list = listed;
    match found {
        Some(index) => list[index] = label.clone(),
        None => list.push(label.clone()),
    }
    set(
        front,
        path,
        &Data::List(list.iter().map(label_data).collect()),
    )
}

/// Says a relationship's label from a branch on.
#[must_use]
pub fn put_label(front: &str, label: &Labelled) -> Option<String> {
    put(front, &[key(LABEL)], label)
}

fn position(front: &str, with: &str) -> Option<usize> {
    read_front(front)?
        .get(CONNECTIONS)?
        .items()
        .iter()
        .position(|item| item.get("with").and_then(Data::word).as_deref() == Some(with))
}

/// Connects the root to another with a label from a branch on, without making a third root.
#[must_use]
pub fn connect(front: &str, with: &str, label: &Labelled) -> Option<String> {
    let Some(found) = position(front, with) else {
        let item = Data::Map(vec![
            ("with".to_owned(), Data::text(with)),
            ("labels".to_owned(), Data::List(vec![label_data(label)])),
        ]);
        return push(front, &[key(CONNECTIONS)], &item);
    };
    put(front, &[key(CONNECTIONS), at(found), key("labels")], label)
}

/// Takes a connection out.
#[must_use]
pub fn disconnect(front: &str, with: &str) -> Option<String> {
    match position(front, with) {
        Some(found) => remove(front, &[key(CONNECTIONS), at(found)]),
        None => Some(front.to_owned()),
    }
}
