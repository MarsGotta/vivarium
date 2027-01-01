//! What the page of a root asks for beyond its properties (P6): the line that says what it is, the
//! sources its values name, the properties other roots use, and taking a removal back.

use std::collections::BTreeMap;
use std::path::Path;

use vivarium_core::{properties_of, read_front, split};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::templates::root_types_of;
use crate::roots::api::convert::turns;
use crate::roots::page::{
    RemovedProperty, RootPageData, UsedProperty, incoming, knows, linked_from, other_fronts,
    page_of,
};
use crate::roots::property_views::PropertyChange;
use crate::roots::property_views::change::described;
use crate::roots::templates::give_templates;
use crate::roots::{self, OpenRoot};
use crate::store::Directory;

fn text_of(work: &Directory, root_id: &str) -> Result<String, EngineError> {
    String::from_utf8(work.read(Path::new(root_id))?)
        .map_err(|_| EngineError::Invalid("the root is not text".to_owned()))
}

impl Engine {
    /// The line and the sources of a root. Reading writes nothing.
    ///
    /// # Errors
    /// When the root is not there or is not text.
    pub fn root_page(&self, work_id: &str, root_id: &str) -> Result<RootPageData, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let roots = roots::root_sources(&directory);
        let mut page = match roots.iter().find(|root| root.id == root_id) {
            Some(own) => page_of(&own.source),
            // A replaced root is in no list of roots, and still has its page.
            None => page_of(&text_of(&directory, root_id)?),
        };
        let others = other_fronts(roots, root_id);
        page.incoming = incoming(&others, root_id);
        page.linked_from = linked_from(&others, root_id);
        page.knows = knows(&others, root_id);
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
        let kept = self.keep_to_convert(work_id, root_id, |_| true)?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let space = state.root()?.to_path_buf();
        let mut root = OpenRoot::read(work.path(), root_id)?;
        let converts = turns(kept.as_ref(), &root);
        let types = root_types_of(work.path());
        root.change_properties(&mut state.store, &types, base, converts, |front| {
            described(front, words.trim())
        })?;
        if converts {
            give_templates(&mut state.store, &space, work.path());
        }
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(root.revision().to_owned())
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
        let before = text_of(&Directory::open(&work)?, root_id)?;
        let change = PropertyChange::Remove {
            name: name.to_owned(),
        };
        let directory = Directory::open(&work)?;
        let mut undo = String::new();
        self.write_root_property((work_id, root_id), base, &change, |store, written| {
            undo = format!("property-{written}");
            roots::undo::keep(store, &directory, &undo, root_id, &before, written)?;
            roots::undo::of_header(store, &directory, &undo)
        })?;
        let properties = self.root_properties(work_id, root_id)?;
        Ok(RemovedProperty { properties, undo })
    }

    /// Puts back what a removal took, while the root holds exactly what the removal wrote.
    ///
    /// # Errors
    /// When the root changed since, or there is nothing to take back.
    pub fn undo_root_removal(&self, work_id: &str, undo: &str) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        roots::undo::restore(&mut state.store, &Directory::open(work.path())?, undo)?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }
}
