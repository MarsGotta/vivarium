//! A front matter read and edited as data. An edit changes only the lines that change: the YAML is
//! never serialised again, so unknown keys, comments, order and quoting stay as the author left them.

use saphyr::{LoadableYamlNode, MarkedYaml, Scalar, YamlData};

use crate::front::frontmatter::yaml_between_fences;

mod edit;
mod emit;

/// A value of the YAML, with the keys of a mapping in the order of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Data {
    /// Nothing, as in `key:` or `~`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// Any other number, kept as it prints.
    Float(String),
    /// A string.
    Text(String),
    /// A sequence.
    List(Vec<Data>),
    /// A mapping.
    Map(Vec<(String, Data)>),
}

/// One step of the way to a value: a key of a mapping or a position in a sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The key of a mapping.
    Key(String),
    /// The position in a sequence; the length appends.
    Index(usize),
}

/// The step for a key.
#[must_use]
pub fn key(name: &str) -> Step {
    Step::Key(name.to_owned())
}

/// The step for a position.
#[must_use]
pub(crate) const fn at(index: usize) -> Step {
    Step::Index(index)
}

impl Data {
    /// A string value.
    #[must_use]
    pub fn text(value: &str) -> Data {
        Data::Text(value.to_owned())
    }

    /// The value under a key of a mapping.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Data> {
        match self {
            Data::Map(entries) => entries.iter().find(|(key, _)| key == name).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The items of a sequence, or none.
    #[must_use]
    pub fn items(&self) -> &[Data] {
        match self {
            Data::List(items) => items,
            _ => &[],
        }
    }

    /// The words of a scalar: what a person would read, whatever YAML took it for.
    #[must_use]
    pub fn word(&self) -> Option<String> {
        match self {
            Data::Text(text) | Data::Float(text) => Some(text.clone()),
            Data::Int(number) => Some(number.to_string()),
            Data::Bool(flag) => Some(flag.to_string()),
            _ => None,
        }
    }

    /// The words of a scalar, or of every scalar of a sequence.
    #[must_use]
    pub fn words(&self) -> Vec<String> {
        match self {
            Data::List(items) => items.iter().filter_map(Data::word).collect(),
            other => other.word().into_iter().collect(),
        }
    }

    /// The value at the end of a path.
    #[must_use]
    pub fn at_path(&self, path: &[Step]) -> Option<&Data> {
        path.iter().try_fold(self, |node, step| match step {
            Step::Key(name) => node.get(name),
            Step::Index(index) => node.items().get(*index),
        })
    }
}

/// The mapping of a front matter with its `---` lines. None when it does not read as one mapping.
#[must_use]
pub fn read_front(front: &str) -> Option<Data> {
    parse(yaml_between_fences(front)?)
}

fn parse(yaml: &str) -> Option<Data> {
    let documents = MarkedYaml::load_from_str(yaml).ok()?;
    match documents.as_slice() {
        [] => Some(Data::Map(Vec::new())),
        [one] => match data_of(one) {
            Data::Null => Some(Data::Map(Vec::new())),
            map @ Data::Map(_) => Some(map),
            _ => None,
        },
        _ => None,
    }
}

fn data_of(node: &MarkedYaml<'_>) -> Data {
    match &node.data {
        YamlData::Value(scalar) => scalar_of(scalar),
        YamlData::Sequence(items) => Data::List(items.iter().map(data_of).collect()),
        YamlData::Mapping(entries) => Data::Map(
            entries
                .iter()
                .map(|(key, value)| (data_of(key).word().unwrap_or_default(), data_of(value)))
                .collect(),
        ),
        YamlData::Tagged(_, inner) => data_of(inner),
        _ => Data::Null,
    }
}

fn scalar_of(scalar: &Scalar<'_>) -> Data {
    match scalar {
        Scalar::Null => Data::Null,
        Scalar::Boolean(flag) => Data::Bool(*flag),
        Scalar::Integer(number) => Data::Int(*number),
        Scalar::FloatingPoint(number) => Data::Float(number.to_string()),
        Scalar::String(text) => Data::Text(text.to_string()),
    }
}

/// Puts `value` at `path`, making whatever is missing on the way. None when the front matter does
/// not read or the change cannot be made without touching something else.
#[must_use]
pub fn set(front: &str, path: &[Step], value: &Data) -> Option<String> {
    edit::change(front, path, Some(value))
}

/// Adds `item` at the end of the sequence at `path`, making the sequence when it is not there.
#[must_use]
pub fn push(front: &str, path: &[Step], item: &Data) -> Option<String> {
    let found = read_front(front)?;
    let length = found.at_path(path).map_or(0, |list| list.items().len());
    // An empty list of the root is written again as a block, not as `[...]` on one line.
    if length == 0 && matches!(path, [Step::Key(_)]) && found.at_path(path).is_some() {
        let without = remove(front, path)?;
        return set(&without, path, &Data::List(vec![item.clone()]));
    }
    let mut wanted = path.to_vec();
    wanted.push(at(length));
    set(front, &wanted, item)
}

/// Takes what is at `path` out. A front matter that has nothing there is given back as it is.
#[must_use]
pub fn remove(front: &str, path: &[Step]) -> Option<String> {
    if read_front(front)?.at_path(path).is_none() {
        return Some(front.to_owned());
    }
    edit::change(front, path, None)
}

/// What is at `path` in words the author can read: its lines in the file, or the same value on one
/// line when it has none of its own.
#[must_use]
pub(crate) fn source(front: &str, path: &[Step]) -> Option<String> {
    let data = read_front(front)?;
    let value = data.at_path(path)?;
    Some(edit::lines(front, path).unwrap_or_else(|| emit::flow(value)))
}

/// A front matter written from data alone, for a view that is only read.
#[must_use]
pub fn write_front(entries: &[(String, Data)]) -> String {
    let lines: String = entries
        .iter()
        .flat_map(|(name, value)| {
            emit::entry(&format!("{}:", emit::flow(&Data::text(name))), 0, value)
        })
        .map(|line| format!("{line}\n"))
        .collect();
    format!("---\n{lines}---\n")
}

#[cfg(test)]
mod tests;
