use std::path::Path;

use crate::base::error::EngineError;
use crate::engine::{Engine, State};
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::roots::api::convert::turns;
use crate::roots::payload::{RootEdits, RootView};
use crate::roots::templates::give_templates;

impl Engine {
    /// Opens a root, marking it read-only when its front matter is unreadable.
    ///
    /// # Errors
    /// When the file or work is missing or the path leaves the work.
    pub fn open_root(&self, work_id: &str, id: &str) -> Result<RootView, EngineError> {
        let mut state = self.state();
        let work = state.work(work_id)?;
        let read =
            roots::OpenRoot::read(&work, id)?.or_good(|id, now| state.good_text(work_id, id, now));
        // Read again with the bytes its page has, its blocks keep the ids the page knows them by, wherever the file is now.
        let held = state.open_root.take();
        let root = held.and_then(|held| held.kept_as(&read)).unwrap_or(read);
        let view = root.view(&root_types_of(&work));
        state.open_root = Some(root);
        Ok(view)
    }

    /// Saves the edits to the open root, if they still apply to the on-disk revision.
    ///
    /// # Errors
    /// When the root is read-only, has changed outside the app or the store cannot write it.
    pub fn save_root(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        changes: RootEdits,
    ) -> Result<RootView, EngineError> {
        let kept = self.keep_to_convert(work_id, id, |_| changes.says_something())?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let space = state.root()?.to_path_buf();
        let text = changes.blocks.is_some();
        let mut root = state.root_to_save((work.path(), id), base, &changes)?;
        let converts = turns(kept.as_ref(), &root);
        if converts {
            give_templates(&mut state.store, &space, work.path());
        }
        let confirmed = (changes.confirm == Some(true)).then(|| self.today());
        let types = &root_types_of(work.path());
        let how = (confirmed.as_deref(), converts);
        let view = root.save(&mut state.store, types, changes, how)?;
        if text {
            state.open_root = Some(root);
        }
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(view)
    }
}

impl State {
    /// A root as its file is now. The blocks of the open one are named as its page names them while its text is the same.
    pub(super) fn read_root(&self, work: &Path, id: &str) -> Result<roots::OpenRoot, EngineError> {
        let root = roots::OpenRoot::read(work, id)?;
        let open = self.open_root.as_ref();
        Ok(open.and_then(|open| root.named_as(open)).unwrap_or(root))
    }

    /// The root `changes` go over, as its file is now: the open one, for its text. What Vivarium itself wrote in its header (a line
    /// of the map, a date, another property) stays, told to the page or not, and what the page saves goes in with it. A text that is
    /// not the one the page was given, or another program's hand, is hers to weigh.
    fn root_to_save(
        &self,
        (work, id): (&Path, &str),
        base: &str,
        changes: &RootEdits,
    ) -> Result<roots::OpenRoot, EngineError> {
        let text = changes.blocks.is_some();
        let open = self.open_root.as_ref();
        let open = open.filter(|open| open.matches(work, id));
        if text && open.is_none() {
            let why = "the root is not the open one".to_owned();
            return Err(EngineError::Invalid(why));
        }
        // A page that did not take the text the root was last opened with goes on showing the one before.
        let open = open.filter(|open| changes.fits_the_text(open.revision(), base));
        let now = roots::OpenRoot::read(work, id).map_err(|_| EngineError::ExternalEditConflict)?;
        let seen = now.revision() == base;
        let left = self.store.left_at(&now.path());
        let ours = left.filter(|_| changes.fits_any_header());
        match open.and_then(|open| now.named_as(open)) {
            Some(named) if seen || ours == Some(now.revision()) => Ok(named),
            None if seen && !text => Ok(now),
            _ => Err(EngineError::ExternalEditConflict),
        }
    }
}
