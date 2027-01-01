//! «Quién sabe qué» over the open work: the table. A cross changes through `change_discovery`.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::roots::additions::Log;
use crate::store::Directory;
use crate::story::who_knows::{self, Study, WhoKnows};
use crate::tree;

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
        let types = &root_types_of(&path);
        let found: Vec<_> = roots::catalogue(&path, types)?
            .roots
            .into_iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .collect();
        let nodes = tree::scan_open(&work, &kit);
        let log = Log::read(&work)?;
        let knower_types = kit::additions(&kit).knower_types;
        let moves = tree::Locations::read(&work)?;
        let read = who_knows::read(
            &Study {
                work: &work,
                nodes: &nodes,
                kit: &kit,
                types,
                knower_types: &knower_types,
                roots: &found,
                log: &log.entries,
                moves: &moves,
            },
            through,
            drafts,
        );
        Ok(WhoKnows {
            moments: read.moments,
            moment: read.moment,
            people: read.people,
            secrets: read.secrets,
            notes: self.old_notes(&work, &nodes),
        })
    }
}
