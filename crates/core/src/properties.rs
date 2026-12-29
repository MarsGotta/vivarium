//! A root's properties, connections and label (P6): what the file says, and the edits to it. Every
//! edit goes through [`crate::front_data`], so it changes only its own lines and what Vivarium does
//! not know stays as it was.

use unicode_normalization::UnicodeNormalization;

use crate::front_data::{Data, Step, at, key, push, read_front, remove, set, source};

mod edit;
mod holding;
mod legacy;
mod links;
mod project;
mod write_back;

pub(crate) use edit::append_value;
pub use edit::{
    add_property, put_value, remove_property, remove_value, rename_property, replace_value,
    set_options,
};
pub use holding::{Dated, Holding, holding, holding_at, latest};
pub use legacy::{Converted, OldField, OldShape, convert_root, has_old_fields, root_properties};
pub use links::{
    Connection, Labelled, connect, disconnect, put_label, read_connections, read_label,
};
pub use project::{Moment, old_view};
pub use write_back::edit_old;

/// The key of a root's properties.
pub const PROPERTIES: &str = "x-vivarium-properties";
/// The key of the connections a root was given.
pub const CONNECTIONS: &str = "x-vivarium-connections";
/// The key of a relationship's label.
pub const LABEL: &str = "x-vivarium-label";

/// The front matter marked as one of the new format: it says its properties, though it has none.
/// Whoever writes it afterwards never gives it an old key back.
#[must_use]
pub fn mark_new(front: &str) -> String {
    match read_front(front) {
        Some(data) if data.get(PROPERTIES).is_none() => {
            set(front, &[key(PROPERTIES)], &Data::List(Vec::new()))
                .unwrap_or_else(|| front.to_owned())
        }
        _ => front.to_owned(),
    }
}

/// What a property holds, which decides what Vivarium does with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holds {
    /// A sentence or a paragraph.
    Text,
    /// Several things.
    List,
    /// One of those written.
    Option,
    /// One root or several.
    Root,
    /// A day of the telling's time, or a branch.
    Moment,
    /// Who knows, who suspects and who does not yet.
    WhoKnows,
    /// A text for each chosen root.
    TextPerRoot,
    /// A word Vivarium does not know: shown as text, written back as it was.
    Unknown(String),
}

/// The words of the file, in the order the kinds are offered.
const HOLDS: [(&str, Holds); 7] = [
    ("text", Holds::Text),
    ("list", Holds::List),
    ("option", Holds::Option),
    ("root", Holds::Root),
    ("moment", Holds::Moment),
    ("who-knows", Holds::WhoKnows),
    ("text-per-root", Holds::TextPerRoot),
];

impl Holds {
    /// The kind a word of the file names.
    #[must_use]
    pub fn read(word: &str) -> Holds {
        HOLDS
            .iter()
            .find(|(name, _)| *name == word)
            .map_or_else(|| Holds::Unknown(word.to_owned()), |(_, kind)| kind.clone())
    }

    /// The word of the file.
    #[must_use]
    pub fn word(&self) -> &str {
        match self {
            Holds::Unknown(word) => word,
            known => HOLDS
                .iter()
                .find(|(_, kind)| kind == known)
                .map_or("text", |(name, _)| name),
        }
    }
}

/// What is to come in «who knows»: the value, and where. No place means undecided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    /// `knows`, `suspects` or `not-yet`.
    pub value: String,
    /// The branch, when it is decided.
    pub within: Option<String>,
    /// How the branch it was in was called, after the author deleted it.
    pub was: Option<String>,
}

/// One value of a property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyValue {
    /// What it says: a string, or a list.
    pub value: Data,
    /// The branch it holds from; none means since always.
    pub since: Option<String>,
    /// The id of one of the root's `sources`.
    pub source: Option<String>,
    /// Whose text it is, in a text for each root.
    pub of: Option<String>,
    /// Who knows, in «who knows»: a root's path or `reader`.
    pub who: Option<String>,
    /// What is to come, in «who knows».
    pub planned: Option<Planned>,
    /// What that person thinks until then.
    pub believes: Option<String>,
    /// Every other key of the value, such as what was understood of a moment, as it was.
    pub extra: Vec<(String, Data)>,
}

/// The keys of a value that have a field of their own, in the order they are written.
const VALUE_KEYS: [&str; 7] = [
    "who", "of", "value", "since", "source", "planned", "believes",
];

impl PropertyValue {
    /// A value with nothing but what it says.
    #[must_use]
    pub fn of_words(words: &str) -> Self {
        Self::of_data(Data::text(words))
    }

    /// A value with nothing but its data.
    #[must_use]
    pub fn of_data(value: Data) -> Self {
        Self {
            value,
            since: None,
            source: None,
            of: None,
            who: None,
            planned: None,
            believes: None,
            extra: Vec::new(),
        }
    }

    fn read(data: &Data) -> Self {
        let word = |name: &str| data.get(name).and_then(Data::word);
        let Data::Map(entries) = data else {
            return Self::of_data(data.clone());
        };
        Self {
            value: data.get("value").cloned().unwrap_or(Data::Null),
            since: word("since"),
            source: word("source"),
            of: word("of"),
            who: word("who"),
            planned: data.get("planned").map(|planned| Planned {
                value: planned
                    .get("value")
                    .and_then(Data::word)
                    .unwrap_or_default(),
                within: planned.get("in").and_then(Data::word),
                was: planned.get("was").and_then(Data::word),
            }),
            believes: word("believes"),
            extra: entries
                .iter()
                .filter(|(name, _)| !VALUE_KEYS.contains(&name.as_str()))
                .cloned()
                .collect(),
        }
    }

    /// What a key of the value holds, in the file.
    fn data_of(&self, name: &str) -> Option<Data> {
        let word = |value: &Option<String>| value.as_deref().map(Data::text);
        match name {
            "value" => (self.value != Data::Null).then(|| self.value.clone()),
            "who" => word(&self.who),
            "of" => word(&self.of),
            "since" => word(&self.since),
            "source" => word(&self.source),
            "believes" => word(&self.believes),
            "planned" => self.planned.as_ref().map(Planned::data),
            _ => None,
        }
    }

    /// What a key of the value holds, known or not.
    fn key_data(&self, name: &str) -> Option<Data> {
        self.data_of(name).or_else(|| {
            self.extra
                .iter()
                .find(|(extra, _)| extra == name)
                .map(|(_, data)| data.clone())
        })
    }

    /// The value as the file writes it.
    #[must_use]
    pub fn data(&self) -> Data {
        let known = VALUE_KEYS
            .iter()
            .filter_map(|name| Some(((*name).to_owned(), self.data_of(name)?)));
        Data::Map(known.chain(self.extra.iter().cloned()).collect())
    }

    /// The words of the value, for whoever reads it as text.
    #[must_use]
    pub fn words(&self) -> Vec<String> {
        self.value.words()
    }
}

impl Planned {
    fn data(&self) -> Data {
        let mut entries = vec![("value".to_owned(), Data::text(&self.value))];
        if let Some(within) = &self.within {
            entries.push(("in".to_owned(), Data::text(within)));
        }
        if let Some(was) = &self.was {
            entries.push(("was".to_owned(), Data::text(was)));
        }
        Data::Map(entries)
    }
}

/// A named piece of a root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    /// Its name, which joins it to its template.
    pub name: String,
    /// What it holds.
    pub holds: Holds,
    /// Its values, in the order of the file.
    pub values: Vec<PropertyValue>,
    /// The options to choose from, for one of a root alone that holds one of them.
    pub options: Vec<String>,
}

impl Property {
    fn read(data: &Data) -> Option<Self> {
        let name = data.get("name").and_then(Data::word)?;
        let holds = data.get("holds").and_then(Data::word);
        Some(Self {
            name,
            holds: Holds::read(holds.as_deref().unwrap_or("text")),
            values: data
                .get("values")
                .map_or(&[][..], Data::items)
                .iter()
                .map(PropertyValue::read)
                .collect(),
            options: data.get("options").map(Data::words).unwrap_or_default(),
        })
    }
}

/// Whether two names of a property are the same one: neither case nor accents count. The `ñ` is a
/// letter of its own.
#[must_use]
pub fn same_property(a: &str, b: &str) -> bool {
    loose(a) == loose(b)
}

/// A name without case, accents or spaces around.
#[must_use]
pub fn loose(name: &str) -> String {
    crate::normalize_name(name.trim())
        .nfd()
        .filter(|c| !matches!(c, '\u{300}' | '\u{301}' | '\u{302}' | '\u{308}'))
        .nfc()
        .collect()
}

/// The properties a front matter lists, in the order of the file. An item with no name is not one,
/// and stays in the file.
#[must_use]
pub fn read_properties(front: &str) -> Vec<Property> {
    read_front(front).map_or_else(Vec::new, |data| properties_of(&data))
}

/// The properties of a front matter already read.
#[must_use]
pub fn properties_of(data: &Data) -> Vec<Property> {
    data.get(PROPERTIES)
        .map_or(&[][..], Data::items)
        .iter()
        .filter_map(Property::read)
        .collect()
}

/// The entries of the list of properties that do not read as one, each as it stands in the file. A
/// list that is not a list counts as one. They are shown, and no change writes over them.
#[must_use]
pub fn unread_properties(front: &str) -> Vec<String> {
    let Some(data) = read_front(front) else {
        return Vec::new();
    };
    match data.get(PROPERTIES) {
        None | Some(Data::Null) => Vec::new(),
        Some(Data::List(items)) => items
            .iter()
            .enumerate()
            .filter(|(_, item)| Property::read(item).is_none())
            .filter_map(|(index, _)| source(front, &[key(PROPERTIES), at(index)]))
            .collect(),
        Some(_) => source(front, &[key(PROPERTIES)]).into_iter().collect(),
    }
}

#[cfg(test)]
mod legacy_tests;
#[cfg(test)]
mod tests;
