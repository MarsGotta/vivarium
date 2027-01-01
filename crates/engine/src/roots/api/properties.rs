//! A root's properties: reading them with their history and changing them one at a time.

use std::path::Path;

use vivarium_core::{
    Labelled, properties_of, read_connections, read_front, read_label, split, unread_properties,
};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::templates::{BLANK, root_types_of};
use crate::roots::api::convert::turns;
use crate::roots::properties::{Standing, add_missing, carried, resolved};
use crate::roots::property_views::change::changed;
use crate::roots::property_views::{ConnectionView, PropertyChange, RootProperties};
use crate::roots::templates::give_templates;
use crate::roots::{self, NewRelation, OpenRoot, property_views as views};
use crate::store::{self, Directory, Store};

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
            unknown_template: unknown_template(&work, template.as_deref()),
            template,
            unread: unread_properties(front),
        };
        if Standing::wanted(&told) {
            Standing::read(&work, &self.work_kit(&work), root_id)?.tell(&mut told);
        }
        Ok(told)
    }

    /// «Crear su raíz»: the connection of two roots becomes a Relationship that holds them both,
    /// with the labels the connection had and since when (E141). One the pair already has is
    /// answered, and the connection stays.
    ///
    /// # Errors
    /// When there is no such connection, or the two cannot be in a relationship.
    pub fn create_connection_root(
        &self,
        work_id: &str,
        root_id: &str,
        base: &str,
        with: &str,
    ) -> Result<NewRelation, EngineError> {
        let connection = self.connection_at(work_id, root_id, base, with)?;
        let other = resolved(root_id, with)?;
        let made = self.create_relation(work_id, root_id, &other, "")?;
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
            view: self.peek_root(work_id, &relation)?,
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
        self.write_root_property((work_id, root_id), base, change, |_, _| Ok(()))?;
        self.root_properties(work_id, root_id)
    }

    /// The writing of that change. `then` is told the revision that was written while the files are still held: the file may say
    /// something else a moment later, when another program writes it.
    pub(super) fn write_root_property(
        &self,
        (work_id, root_id): (&str, &str),
        base: &str,
        change: &PropertyChange,
        then: impl FnOnce(&mut Store, &str) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        let kept = self.keep_to_convert(work_id, root_id, |_| true)?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let space = state.root()?.to_path_buf();
        let mut root = OpenRoot::read(work.path(), root_id)?;
        let converts = turns(kept.as_ref(), &root);
        let types = root_types_of(work.path());
        root.change_properties(&mut state.store, &types, base, converts, |front| {
            changed(front, change).map(|next| vivarium_core::mark_new(&next))
        })?;
        if converts {
            give_templates(&mut state.store, &space, work.path());
        }
        let told = then(&mut state.store, root.revision());
        let work = work.clone();
        drop(hold);
        drop(kept);
        self.refresh_mentions(work.path(), work_id);
        told
    }
}

fn unknown_template(work: &Path, template: Option<&str>) -> bool {
    let Some(template) = template else {
        return true;
    };
    template != BLANK && !root_types_of(work).iter().any(|kind| kind.id == template)
}
