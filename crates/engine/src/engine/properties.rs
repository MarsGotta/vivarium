//! A root's properties: reading them with their history and changing them one at a time.

use std::path::Path;

use vivarium_core::{
    Holds, Labelled, add_property, connect, disconnect, properties_of, put_value, read_connections,
    read_front, read_label, read_properties, remove_property, remove_value, rename_property, split,
    unread_properties,
};

use vivarium_core::Kit;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::property_views::{
    self as views, ConnectionView, LabelView, PropertyChange, RootProperties, SinceBranch,
};
use crate::roots::{self, NewRelation, OpenRoot};
use crate::store::{self, Directory};
use crate::tree::{self, Locations, Node};

fn holds_of(front: &str, name: &str) -> Option<Holds> {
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
fn linked(front: &str, change: &PropertyChange) -> Option<String> {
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

impl Engine {
    /// What a root says about itself. Reading it writes nothing.
    ///
    /// # Errors
    /// When the root is not there or is not text.
    pub fn root_properties(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<RootProperties, EngineError> {
        let work = self.work(work_id)?;
        let bytes = Directory::open(&work)?.read(Path::new(root_id))?;
        let revision = store::hash(&bytes);
        let source = String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the root is not text".to_owned()))?;
        let front = roots::turned(&source);
        let front = split(&front).front;
        let properties = read_front(front).map_or_else(Vec::new, |data| properties_of(&data));
        let template = vivarium_core::field(front, "type").filter(|kind| !kind.is_empty());
        let mut told = RootProperties {
            revision,
            properties: properties.iter().map(views::property).collect(),
            connections: read_connections(front)
                .iter()
                .map(views::connection)
                .collect(),
            label: views::label(&read_label(front)),
            unknown_template: self.unknown_template(&work, template.as_deref()),
            template,
            unread: unread_properties(front),
        };
        Standing::read(&work, &self.work_kit(&work), root_id)?.tell(&mut told);
        Ok(told)
    }

    fn unknown_template(&self, work: &Path, template: Option<&str>) -> bool {
        let Some(template) = template else {
            return true;
        };
        template != crate::templates::BLANK
            && !self
                .root_types_for(work)
                .iter()
                .any(|kind| kind.id == template)
    }

    /// «Crear su raíz»: the connection of two roots becomes a Relationship that holds them both,
    /// with the labels the connection had and since when (E141). One the pair already has is
    /// opened, and the connection stays.
    ///
    /// # Errors
    /// When there is no such connection, or the two cannot be in a relationship.
    pub fn create_connection_root(
        &self,
        work_id: &str,
        root_id: &str,
        base: &str,
        with: &str,
        date: &str,
    ) -> Result<NewRelation, EngineError> {
        let connection = self.connection_at(work_id, root_id, base, with)?;
        let other = resolved(root_id, with)?;
        let made = self.create_relation(work_id, root_id, &other, "", date)?;
        if made.existing {
            return Ok(made);
        }
        let relation = made.view.summary.id.clone();
        let mut labels = carried(root_id, &relation, &connection.labels);
        add_missing(
            &mut labels,
            self.take_back_connections(work_id, &other, root_id, &relation)?,
        );
        self.label_relation(work_id, &relation, &labels)?;
        self.disconnect_root(work_id, root_id, with)?;
        Ok(NewRelation {
            view: self.open_root(work_id, &relation)?,
            existing: false,
        })
    }

    fn connection_at(
        &self,
        work_id: &str,
        root_id: &str,
        base: &str,
        with: &str,
    ) -> Result<ConnectionView, EngineError> {
        let told = self.root_properties(work_id, root_id)?;
        if told.revision != base {
            return Err(EngineError::ExternalEditConflict);
        }
        told.connections
            .into_iter()
            .find(|one| one.with == with)
            .ok_or_else(|| EngineError::NotFound(with.to_owned()))
    }

    fn disconnect_root(&self, work_id: &str, root_id: &str, with: &str) -> Result<(), EngineError> {
        let base = self.root_properties(work_id, root_id)?.revision;
        let gone = PropertyChange::Disconnect {
            with: with.to_owned(),
        };
        self.change_root_property(work_id, root_id, &base, &gone)
            .map(|_| ())
    }

    /// Takes out what `other` says of a connection with `root`, and gives its labels.
    fn take_back_connections(
        &self,
        work_id: &str,
        other: &str,
        root: &str,
        relation: &str,
    ) -> Result<Vec<Labelled>, EngineError> {
        let mut labels = Vec::new();
        for connection in self.root_properties(work_id, other)?.connections {
            if resolved(other, &connection.with)? == root {
                add_missing(&mut labels, carried(other, relation, &connection.labels));
                self.disconnect_root(work_id, other, &connection.with)?;
            }
        }
        Ok(labels)
    }

    fn label_relation(
        &self,
        work_id: &str,
        relation: &str,
        labels: &[Labelled],
    ) -> Result<(), EngineError> {
        for label in labels.iter().filter(|label| !label.value.is_empty()) {
            let base = self.root_properties(work_id, relation)?.revision;
            let change = PropertyChange::Label {
                label: label.value.clone(),
                since: label.since.clone(),
            };
            self.change_root_property(work_id, relation, &base, &change)?;
        }
        Ok(())
    }

    /// Makes one change to a root's properties or connections, on the revision the author saw.
    /// A root in the old format is turned first, after its version is kept. Versions undo it.
    ///
    /// # Errors
    /// When the root changed outside, cannot be edited or the change does not apply.
    pub fn change_root_property(
        &self,
        work_id: &str,
        root_id: &str,
        base: &str,
        change: &PropertyChange,
    ) -> Result<RootProperties, EngineError> {
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let space = state.root()?.to_path_buf();
        let mut root = OpenRoot::read(&work, root_id)?;
        let converts = self.may_convert(&space, &work, &root);
        let types = self.root_types_for(&work);
        root.change_properties(&mut state.store, &types, base, converts, |front| {
            changed(front, change).map(|next| vivarium_core::mark_new(&next))
        })?;
        if converts {
            self.give_templates(&mut state.store, &space, &work);
        }
        state.keep_open(&work, root_id, root);
        drop(_files);
        drop(state);
        drop(_recording);
        self.refresh_mentions(&work, work_id);
        self.root_properties(work_id, root_id)
    }
}

/// Where the branches stand, to say it of each `since`.
struct Standing<'a> {
    root: &'a str,
    nodes: Vec<Node>,
    locations: Locations,
}

impl<'a> Standing<'a> {
    fn read(work: &Path, kit: &Kit, root: &'a str) -> Result<Self, EngineError> {
        let directory = Directory::open(work)?;
        Ok(Self {
            root,
            nodes: tree::scan_open(&directory, kit),
            locations: Locations::read(&directory)?,
        })
    }

    fn of(&self, since: Option<&str>) -> Option<SinceBranch> {
        let written = resolved(self.root, since?).ok()?;
        let now = self.locations.current(&written);
        let at = self.nodes.iter().position(|node| node.id == now);
        Some(SinceBranch {
            id: now.to_owned(),
            label: at.map_or_else(String::new, |at| tree::short_label(&self.nodes, at)),
            position: at.and_then(|at| u32::try_from(at).ok()),
            draft: at.is_some_and(|at| !self.nodes[at].firm),
            gone: at.is_none(),
        })
    }

    fn tell(&self, told: &mut RootProperties) {
        for value in told.properties.iter_mut().flat_map(|one| &mut one.values) {
            value.branch = self.of(value.since.as_deref());
        }
        let connections = told.connections.iter_mut().flat_map(|one| &mut one.labels);
        for label in connections.chain(&mut told.label) {
            label.branch = self.of(label.since.as_deref());
        }
    }
}

/// The id in the work of what a root writes as `reference`.
fn resolved(root: &str, reference: &str) -> Result<String, EngineError> {
    roots::reference_path(root, reference)
        .and_then(|path| path.to_str().map(str::to_owned))
        .ok_or_else(|| EngineError::NotFound(reference.to_owned()))
}

/// Labels as the relationship writes them: each `since` seen from where it is.
fn carried(from: &str, relation: &str, labels: &[LabelView]) -> Vec<Labelled> {
    let folder = Path::new(relation).parent().unwrap_or(Path::new(""));
    let since = |written: &str| {
        resolved(from, written).map_or_else(
            |_| written.to_owned(),
            |target| roots::relative(folder, &target),
        )
    };
    labels
        .iter()
        .map(|label| Labelled {
            value: label.value.clone(),
            since: label.since.as_deref().map(since),
        })
        .collect()
}

fn add_missing(labels: &mut Vec<Labelled>, more: Vec<Labelled>) {
    for label in more {
        if !labels.iter().any(|one| one.since == label.since) {
            labels.push(label);
        }
    }
}
