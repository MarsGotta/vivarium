//! A root in the old format is turned to properties when it is saved. Before the first one of a
//! work is turned, a version keeps every root as it was.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;

use vivarium_core::{has_old_fields, split};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::roots::convert::{conversion, keep_unconverted, note_conversion};
use crate::roots::{self, OpenRoot};
use crate::store::Directory;
use crate::writing::event::WritingEvent;

/// A root in the old format whose version was kept before the save that turns it. No other version is recorded until it is turned.
pub(crate) struct Kept<'engine> {
    _one_at_a_time: MutexGuard<'engine, ()>,
    revision: String,
}

/// Whether the save of `root` may turn it: what was kept is what the root still holds.
pub(crate) fn turns(kept: Option<&Kept<'_>>, root: &OpenRoot) -> bool {
    kept.is_some_and(|kept| kept.revision == root.revision())
}

impl Engine {
    /// Keeps what a save needs kept before it turns a root in the old format: nothing when the save is not `wanted` to turn it, the
    /// root says nothing the old way, or the version could not be recorded. It is asked before the save takes the state, which is
    /// never held while git runs; only a save that turns a root waits for the version being recorded. A space without versions
    /// turns it anyway.
    pub(crate) fn keep_to_convert(
        &self,
        work_id: &str,
        root_id: &str,
        wanted: impl Fn(&OpenRoot) -> bool,
    ) -> Result<Option<Kept<'_>>, EngineError> {
        let (space, work) = {
            let state = self.state();
            (state.root()?.to_path_buf(), state.work(work_id)?)
        };
        // One that cannot be read is for the save to say so.
        let Ok(root) = OpenRoot::read(&work, root_id) else {
            return Ok(None);
        };
        let fields = roots::old_fields_of_file(root.source());
        if !wanted(&root) || !has_old_fields(split(root.source()).front, fields) {
            return Ok(None);
        }
        let one_at_a_time = lock(&self.recording);
        let kept = self.keep_first(&space, &work, &[root.id()]);
        Ok(kept.then(|| Kept {
            _one_at_a_time: one_at_a_time,
            revision: root.revision().to_owned(),
        }))
    }

    /// Keeps what converting the roots `ids` of a work needs kept first. `false` when it could not
    /// be, so nothing may be converted. A space without versions has nothing to keep.
    pub(crate) fn keep_first(&self, space: &Path, work: &Path, ids: &[&str]) -> bool {
        let Ok(directory) = Directory::open(work) else {
            return false;
        };
        let kept = keep_unconverted(space, &directory, work, (ids, &(self.now)()));
        note_conversion(kept);
        match kept {
            Some(true) => {
                self.tell(WritingEvent::VersionsChanged);
                true
            }
            found => found.is_some(),
        }
    }

    /// Keeps what is needed before files that came from elsewhere are written over roots in the old
    /// format they would convert. Says whether it recorded any version.
    pub(crate) fn keep_before_arrival<'a>(
        &self,
        space: &Path,
        incoming: impl Iterator<Item = (&'a str, &'a [u8])>,
    ) -> bool {
        let mut works: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
        for (work, id) in incoming.filter_map(|(path, after)| conversion(space, path, after)) {
            works.entry(work).or_default().push(id);
        }
        let mut recorded = false;
        for (work, ids) in works {
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            let Ok(directory) = Directory::open(&work) else {
                continue;
            };
            let kept = keep_unconverted(space, &directory, &work, (&ids, &(self.now)()));
            recorded |= kept == Some(true);
        }
        if recorded {
            self.tell(WritingEvent::VersionsChanged);
        }
        recorded
    }
}
