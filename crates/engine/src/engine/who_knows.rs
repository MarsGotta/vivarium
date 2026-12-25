//! «Quién sabe qué» over the open work: the table, and changing a cross in the secret's file.

use super::additions::splice;
use super::{Engine, lock};
use crate::additions::{AdditionOutcome, Log};
use crate::error::EngineError;
use crate::roots;
use crate::store::{self, Directory};
use crate::tree;
use crate::who_knows::{self, Change, KnowsState, Study, WhoKnows};

impl Engine {
    /// Who knows each secret at the end of `through` (the last part with words when none is given).
    ///
    /// # Errors
    /// When the work is not there.
    pub fn who_knows(
        &self,
        work_id: &str,
        through: Option<&str>,
        drafts: bool,
    ) -> Result<WhoKnows, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let kit = self.work_kit(&path);
        let types = self.root_types_for(&path);
        let found: Vec<_> = roots::catalogue(&path, types)?
            .roots
            .into_iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .collect();
        let nodes = tree::scan_open(&work, &kit);
        let log = Log::read(&work)?;
        let knower_types = crate::kit::additions(&kit).knower_types;
        let read = who_knows::read(
            &Study {
                work: &work,
                nodes: &nodes,
                kit: &kit,
                types,
                knower_types: &knower_types,
                roots: &found,
                log: &log.entries,
            },
            through,
            drafts,
        );
        Ok(WhoKnows {
            moments: read.moments,
            moment: read.moment,
            people: read.people,
            secrets: read.secrets,
            notes: self.knowledge_view(work_id)?.notes,
        })
    }

    /// Says what someone knows of a secret at the end of a part, in the secret's file. The outcome's
    /// id takes it back.
    ///
    /// # Errors
    /// When the secret is not there, changed meanwhile or its header cannot take it.
    pub fn set_knows(
        &self,
        work_id: &str,
        (secret, who): (&str, &str),
        moment: &str,
        state: KnowsState,
    ) -> Result<Option<AdditionOutcome>, EngineError> {
        let mut held = lock(&self.state);
        let path = held.work(work_id)?;
        let files = store::review::lock(&path)?;
        let work = Directory::open(&path)?;
        let root = roots::OpenRoot::read(&path, secret)?;
        let id = root.id().to_owned();
        let order: Vec<String> = tree::scan_open(&work, &self.work_kit(&path))
            .into_iter()
            .map(|node| node.id)
            .collect();
        let Some(next) = who_knows::changed(&Change {
            secret: &id,
            file: root.source(),
            who,
            moment,
            state,
            order: &order,
        })?
        else {
            return Ok(None);
        };
        let addition = splice(&mut held, &work, &id, (root.source(), &next))?;
        drop(files);
        let name = root.view(self.root_types_for(&path)).summary.name;
        Ok(Some(AdditionOutcome::Added {
            id: addition,
            root_id: id,
            name,
        }))
    }
}
