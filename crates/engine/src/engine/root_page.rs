//! What the page of a root asks for beyond its properties (P6): the line that says what it is, the
//! sources its values name, the properties other roots use, and taking a removal back.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    Data, Holds, key, properties_of, read_connections, read_front, read_properties, remove, set,
    split,
};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::property_views::{
    self as views, ConnectionView, PropertyChange, PropertyValueView, RootProperties,
};
use crate::roots::{self, OpenRoot};
use crate::store::{self, Directory};

const DESCRIPTION: &str = "description";
const SOURCES: &str = "sources";

/// One of the places a root says its values come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootSourceView {
    /// What a value names it with.
    pub id: String,
    /// The path it is at, as the file writes it.
    pub resource: String,
}

/// A root's line and its sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootPageData {
    /// «En una línea», empty when the root says none.
    pub description: String,
    /// The sources that have an id.
    pub sources: Vec<RootSourceView>,
    /// The connections other roots write towards this one, so that both pages show them (E141).
    pub incoming: Vec<IncomingConnection>,
    /// The properties of other roots that link this one, which shows on both pages (P6).
    pub linked_from: Vec<IncomingLink>,
    /// What this root knows or suspects, as the roots that keep it say it.
    pub knows: Vec<IncomingKnowledge>,
}

/// What a root keeps about another knowing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IncomingKnowledge {
    /// The root that keeps it.
    pub from: String,
    /// Every value it has had for this one, in the order of the file.
    pub values: Vec<PropertyValueView>,
}

/// A property of another root that names this one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IncomingLink {
    /// The root that has the property.
    pub from: String,
    /// The name of the property.
    pub property: String,
}

/// A connection written on another root's file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IncomingConnection {
    /// The root that writes it.
    pub from: String,
    /// The connection, as that file writes it.
    pub connection: ConnectionView,
}

/// A property some root of the work has, and what it holds there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UsedProperty {
    /// Its name.
    pub name: String,
    /// What it holds.
    pub holds: String,
}

fn page_of(source: &str) -> RootPageData {
    let turned = roots::turned(source);
    let Some(data) = read_front(split(&turned).front) else {
        return RootPageData {
            description: String::new(),
            sources: Vec::new(),
            incoming: Vec::new(),
            linked_from: Vec::new(),
            knows: Vec::new(),
        };
    };
    let word = |one: &Data, name: &str| one.get(name).and_then(Data::word);
    let sources = data.get(SOURCES).map_or(&[][..], Data::items);
    RootPageData {
        description: word(&data, DESCRIPTION).unwrap_or_default(),
        sources: sources
            .iter()
            .filter_map(|one| {
                Some(RootSourceView {
                    id: word(one, "id")?,
                    resource: word(one, "resource")?,
                })
            })
            .collect(),
        incoming: Vec::new(),
        linked_from: Vec::new(),
        knows: Vec::new(),
    }
}

/// The connections the other roots of the work write towards `root_id`.
fn incoming(work: &Directory, root_id: &str) -> Vec<IncomingConnection> {
    let mut found = Vec::new();
    for root in roots::root_sources(work) {
        let turned = roots::turned(&root.source);
        for one in read_connections(split(&turned).front) {
            let view = views::connection(&one);
            let target = roots::reference_path(&root.id, &view.with);
            if root.id != root_id && target.as_deref() == Some(Path::new(root_id)) {
                found.push(IncomingConnection {
                    from: root.id.clone(),
                    connection: view,
                });
            }
        }
    }
    found
}

/// The properties of the other roots that hold a root and say this one.
fn linked_from(work: &Directory, root_id: &str) -> Vec<IncomingLink> {
    let mut found = Vec::new();
    for root in roots::root_sources(work) {
        let turned = roots::turned(&root.source);
        if root.id == root_id {
            continue;
        }
        let names = |word: &String| {
            roots::reference_path(&root.id, word).as_deref() == Some(Path::new(root_id))
        };
        found.extend(
            read_properties(split(&turned).front)
                .into_iter()
                .filter(|one| one.holds == Holds::Root)
                .filter(|one| {
                    one.values
                        .iter()
                        .flat_map(|value| value.words())
                        .any(|word| names(&word))
                })
                .map(|one| IncomingLink {
                    from: root.id.clone(),
                    property: one.name,
                }),
        );
    }
    found
}

/// What the other roots say this one knows.
fn knows(work: &Directory, root_id: &str) -> Vec<IncomingKnowledge> {
    let mut found = Vec::new();
    for root in roots::root_sources(work) {
        let turned = roots::turned(&root.source);
        let values: Vec<_> = read_properties(split(&turned).front)
            .iter()
            .filter(|one| one.holds == Holds::WhoKnows)
            .flat_map(|one| views::property(one).values)
            .filter(|value| {
                let who = value
                    .who
                    .as_deref()
                    .and_then(|who| roots::reference_path(&root.id, who));
                who.as_deref() == Some(Path::new(root_id))
            })
            .collect();
        if root.id != root_id && !values.is_empty() {
            found.push(IncomingKnowledge {
                from: root.id.clone(),
                values,
            });
        }
    }
    found
}

/// The header with its line said, or without it when there is nothing to say.
pub(crate) fn described(front: &str, words: &str) -> Option<String> {
    if words.is_empty() {
        remove(front, &[key(DESCRIPTION)])
    } else {
        set(front, &[key(DESCRIPTION)], &Data::text(words))
    }
}

impl Engine {
    /// The line and the sources of a root. Reading writes nothing.
    ///
    /// # Errors
    /// When the root is not there or is not text.
    pub fn root_page(&self, work_id: &str, root_id: &str) -> Result<RootPageData, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let source = String::from_utf8(directory.read(Path::new(root_id))?)
            .map_err(|_| EngineError::Invalid("the root is not text".to_owned()))?;
        let mut page = page_of(&source);
        page.incoming = incoming(&directory, root_id);
        page.linked_from = linked_from(&directory, root_id);
        page.knows = knows(&directory, root_id);
        Ok(page)
    }

    /// The properties the roots of a work have, each name once.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn used_properties(&self, work_id: &str) -> Result<Vec<UsedProperty>, EngineError> {
        let work = self.work(work_id)?;
        let mut used = BTreeMap::new();
        for root in roots::root_sources(&Directory::open(&work)?) {
            let turned = roots::turned(&root.source);
            let Some(data) = read_front(split(&turned).front) else {
                continue;
            };
            for one in properties_of(&data) {
                used.entry(one.name.to_lowercase())
                    .or_insert_with(|| UsedProperty {
                        holds: one.holds.word().to_owned(),
                        name: one.name,
                    });
            }
        }
        Ok(used.into_values().collect())
    }

    /// Writes «En una línea», on the revision the author saw.
    ///
    /// # Errors
    /// When the root changed outside or cannot be edited.
    pub fn describe_root(
        &self,
        work_id: &str,
        root_id: &str,
        base: &str,
        words: &str,
    ) -> Result<String, EngineError> {
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let space = state.root()?.to_path_buf();
        let mut root = OpenRoot::read(&work, root_id)?;
        let converts = self.may_convert(&space, &work, &root);
        let types = self.root_types_for(&work);
        root.change_properties(&mut state.store, &types, base, converts, |front| {
            described(front, words.trim())
        })?;
        if converts {
            self.give_templates(&mut state.store, &space, &work);
        }
        let revision = store::hash(&Directory::open(&work)?.read(Path::new(root_id))?);
        state.keep_open(&work, root_id, root);
        Ok(revision)
    }

    /// Takes a property out, keeping the file as it was so that it can be taken back. Returns the
    /// root's properties and the id to take it back with.
    ///
    /// # Errors
    /// When the root changed outside, cannot be edited or has no such property.
    pub fn remove_root_property(
        &self,
        work_id: &str,
        root_id: &str,
        base: &str,
        name: &str,
    ) -> Result<RemovedProperty, EngineError> {
        let work = self.work(work_id)?;
        let before = String::from_utf8(Directory::open(&work)?.read(Path::new(root_id))?)
            .map_err(|_| EngineError::Invalid("the root is not text".to_owned()))?;
        let change = PropertyChange::Remove {
            name: name.to_owned(),
        };
        let properties = self.change_root_property(work_id, root_id, base, &change)?;
        let undo = format!("property-{}", properties.revision);
        let mut state = lock(&self.state);
        roots::undo::keep(
            &mut state.store,
            &Directory::open(&work)?,
            &undo,
            root_id,
            &before,
            &properties.revision,
        )?;
        Ok(RemovedProperty { properties, undo })
    }

    /// Puts back what a removal took, while the root holds exactly what the removal wrote.
    ///
    /// # Errors
    /// When the root changed since, or there is nothing to take back.
    pub fn undo_root_removal(&self, work_id: &str, undo: &str) -> Result<(), EngineError> {
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let target = roots::undo::restore(&mut state.store, &Directory::open(&work)?, undo)?;
        state.open_root = Some(OpenRoot::read(&work, &target)?);
        drop(_files);
        drop(state);
        drop(_recording);
        self.refresh_mentions(&work, work_id);
        Ok(())
    }
}

/// A root after a property was taken out of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RemovedProperty {
    /// What the root says now.
    pub properties: RootProperties,
    /// What to take the removal back with.
    pub undo: String,
}

#[cfg(test)]
mod tests {
    use super::{described, page_of};

    #[test]
    fn the_line_and_the_sources_are_read_and_the_line_is_written_alone() {
        let file = "---\ntype: Character\ntitle: Nora\nsources:\n  - { id: a1, resource: ../../branches/one.md }\n  - resource: ../../branches/two.md\n---\ntext\n";
        let page = page_of(file);
        assert_eq!(page.description, "");
        assert_eq!(page.sources.len(), 1);
        let front = "---\ntype: Character\ntitle: Nora\n---\n";
        let said = described(front, "Keeps the key").unwrap_or_default();
        assert_eq!(
            said,
            "---\ntype: Character\ntitle: Nora\ndescription: Keeps the key\n---\n"
        );
        assert_eq!(described(&said, "").unwrap_or_default(), front);
    }
}
