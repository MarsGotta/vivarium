//! The words a root says, for the author's search and the assistants': what its header keeps under its
//! kit's keys, every value of every property with whom it is about, and the labels of its connections.

use std::collections::BTreeSet;
use std::path::Path;

use vivarium_core::{
    Holds, Labelled, Property, PropertyValue, READER, holding, properties_of, read_connections,
    read_front, read_label, split,
};

use super::{OpenRoot, own_fields};
use crate::kit::payload::{RootField, RootType};
use crate::roots::Telling;
use crate::roots::payload::{RootSummary, RootValue};

/// The key of what a connection says, which no field has.
const LINK: &str = "link";

/// One stretch of words a root says, and where on its card.
pub(crate) struct Said {
    /// The kit's key or the property's name.
    pub(crate) key: String,
    pub(crate) label: Option<String>,
    /// Whom or what it is about, when a property says one thing for each, or a connection goes there.
    pub(crate) about: Option<String>,
    /// The branch it holds from, as the file writes it.
    pub(crate) since: Option<String>,
    pub(crate) text: String,
}

impl Said {
    fn new(key: &str, label: Option<&str>, text: String) -> Self {
        Self {
            key: key.to_owned(),
            label: label.map(str::to_owned),
            about: None,
            since: None,
            text,
        }
    }
}

impl OpenRoot {
    /// A root as `source` says it, which may be less than its file: what goes to the team.
    pub(crate) fn told(work: &Path, id: &str, source: &str) -> Self {
        Self::holding(work, id.to_owned(), source.as_bytes())
    }

    /// Every word of the card. `moment` keeps to what holds where a run stands; without it, whatever
    /// was ever said.
    pub(super) fn words(
        &self,
        summary: &RootSummary,
        types: &[RootType],
        moment: Option<&Telling<'_>>,
    ) -> Vec<Said> {
        let turned = crate::roots::turned(self.source());
        let front = split(&turned).front;
        let mut said = self.kept_words(summary, front, types);
        if let Some(data) = read_front(front) {
            for property in properties_of(&data) {
                said.extend(match property.holds {
                    Holds::WhoKnows => self.knowing_words(&property, types, moment),
                    _ => self.property_words(&property, moment),
                });
            }
        }
        said.extend(self.label_words(summary, front, types, moment));
        said.extend(self.connection_words(front, moment));
        let mut seen = BTreeSet::new();
        said.retain(|one| seen.insert((one.key.clone(), one.about.clone(), one.text.clone())));
        said
    }

    /// The kit's keys that are no property, and the author's own fields that could not be turned. A
    /// value the card takes from the text's own data sheet is left to the text.
    fn kept_words(&self, summary: &RootSummary, front: &str, types: &[RootType]) -> Vec<Said> {
        let Some(header) = self.header_of(front) else {
            return Vec::new();
        };
        let mut values = self.fields(summary, &header, types);
        values.extend(own_fields(&header));
        values
            .into_iter()
            .filter(|value| !value.from_text && value.field.old.as_deref() != Some("label"))
            .flat_map(|value| self.field_words(value))
            .collect()
    }

    /// The lines of one field of the card.
    fn field_words(&self, value: RootValue) -> Vec<Said> {
        let separator = value.field.separator.as_deref().unwrap_or(" · ");
        let rows = value.records.iter().map(|row| {
            let cells = row.iter().map(|cell| cell.label.as_str());
            let held: Vec<&str> = cells
                .filter(|cell| !cell.is_empty() && !is_path(cell))
                .collect();
            held.join(separator)
        });
        let plain = value.values.iter().filter_map(|one| self.word(one));
        rows.chain(plain)
            .filter(|line| !line.is_empty())
            .map(|line| Said::new(&value.field.key, Some(&value.field.label), line))
            .collect()
    }

    /// A value as words: a reference by the name of what it names, and never a path.
    fn word(&self, value: &str) -> Option<String> {
        self.reference_name(value)
            .or_else(|| (!is_path(value)).then(|| value.to_owned()))
    }

    fn held<'a>(
        &self,
        property: &'a Property,
        moment: Option<&Telling<'_>>,
    ) -> Vec<&'a PropertyValue> {
        let Some(telling) = moment else {
            return property.values.iter().collect();
        };
        let held = holding(&property.values, telling.at(), |since| {
            telling.position(&self.id, since)
        });
        held.into_iter().map(|one| one.now).collect()
    }

    fn property_words(&self, property: &Property, moment: Option<&Telling<'_>>) -> Vec<Said> {
        let name = &property.name;
        let mut said = Vec::new();
        for value in self.held(property, moment) {
            let subject = value.of.as_deref().or(value.who.as_deref());
            let about = subject.and_then(|one| self.word(one));
            for text in value.words().iter().filter_map(|one| self.word(one)) {
                said.push(Said {
                    about: about.clone(),
                    since: value.since.clone(),
                    ..Said::new(name, Some(name), text)
                });
            }
        }
        said
    }

    /// «Who knows» says names, and what each one believes until they know. One who does not know yet is
    /// named only under the kit's words for it: under the property's, they would read as knowing.
    fn knowing_words(
        &self,
        property: &Property,
        types: &[RootType],
        moment: Option<&Telling<'_>>,
    ) -> Vec<Said> {
        let knows = |value: &PropertyValue| value.words().iter().any(|word| word != "not-yet");
        let not_yet = field_read_as(types.iter(), "unaware").map(|field| field.label.as_str());
        let held = self.held(property, moment);
        let name = property.name.as_str();
        let mut said = Vec::new();
        for value in &held {
            let label = if knows(value) {
                Some(name)
            } else if held.iter().any(|one| one.who == value.who && knows(one)) {
                None
            } else {
                not_yet
            };
            if let Some((label, who)) = label.zip(self.person(value)) {
                said.push(Said {
                    since: value.since.clone(),
                    ..Said::new(name, Some(label), who)
                });
            }
        }
        for value in &property.values {
            if let Some(believed) = value.believes.clone() {
                said.push(Said {
                    about: self.person(value),
                    ..Said::new(name, Some(name), believed)
                });
            }
        }
        said
    }

    /// The name of who knows. The reader is no root, and has no words of the author's.
    fn person(&self, value: &PropertyValue) -> Option<String> {
        let who = value.who.as_deref().filter(|who| *who != READER)?;
        self.word(who)
    }

    fn labels(&self, labels: &[Labelled], moment: Option<&Telling<'_>>) -> Vec<Labelled> {
        let Some(telling) = moment else {
            return labels.to_vec();
        };
        let held = holding(labels, telling.at(), |since| {
            telling.position(&self.id, since)
        });
        held.into_iter().map(|one| one.now.clone()).collect()
    }

    /// The root's own dated label, under the kit's word for it.
    fn label_words(
        &self,
        summary: &RootSummary,
        front: &str,
        types: &[RootType],
        moment: Option<&Telling<'_>>,
    ) -> Vec<Said> {
        let kind = types.iter().filter(|kind| kind.id == summary.type_id);
        let field = field_read_as(kind, "label");
        let key = field.map_or("x-vivarium-label", |field| field.key.as_str());
        let label = field.map(|field| field.label.as_str());
        self.labels(&read_label(front), moment)
            .into_iter()
            .map(|one| Said {
                since: one.since,
                ..Said::new(key, label, one.value)
            })
            .collect()
    }

    fn connection_words(&self, front: &str, moment: Option<&Telling<'_>>) -> Vec<Said> {
        let mut said = Vec::new();
        for connection in read_connections(front) {
            let about = self.word(&connection.with);
            for one in self.labels(&connection.labels, moment) {
                said.push(Said {
                    about: about.clone(),
                    since: one.since,
                    ..Said::new(LINK, None, one.value)
                });
            }
        }
        said
    }
}

/// The kit's field that the old format read as `old`.
fn field_read_as<'a>(
    kinds: impl Iterator<Item = &'a RootType>,
    old: &str,
) -> Option<&'a RootField> {
    kinds
        .flat_map(|kind| &kind.fields)
        .find(|field| field.old.as_deref() == Some(old))
}

fn is_path(value: &str) -> bool {
    value.ends_with(".md") && value.contains('/')
}
