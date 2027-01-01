//! What a sync writes and removes on either side, one file at a time, and only when it may: nothing is written over other bytes
//! than the ones the sync read, and no file goes beside another of the same name but for case or accents. Nothing changes under
//! words she is typing (`writing::landing`), which is asked again at the moment of writing.

use crate::engine::Engine;
use crate::phone::rounds::{LeftOut, relative};
use crate::store::spelling::{Spelling, spelling};
use crate::store::{Directory, Moment, WriteError};
use crate::writing::landing::{NotDone, clear_folders};

impl Engine {
    /// Why the file at `path` cannot be moved on the Mac now, when she has it open or is typing in it.
    pub(super) fn keeps_its_place(&self, space: &Directory, path: &str) -> Option<&'static str> {
        let state = self.state();
        let still = state.keeps_still(&space.path().join(path), true);
        still.err().map(|not_done| not_done.reason())
    }

    /// Puts `bytes` at `path`, over the text whose hash is `before`, or where nothing is.
    pub(super) fn land(
        &self,
        space: &Directory,
        path: &str,
        before: Option<&str>,
        bytes: &[u8],
    ) -> Result<(), NotDone> {
        let relative = relative(path).ok_or(NotDone::Waits(LeftOut::NAME))?;
        let whole = space.path().join(&relative);
        let (mut state, _files) = self.to_write(space, &[path])?;
        state.keeps_still(&whole, false)?;
        if before.is_none() && spelling(space, path) == Spelling::Other {
            return Err(NotDone::Waits(LeftOut::SAME_NAME));
        }
        space.parent_of(&relative, true)?;
        state
            .store
            .write_proposal(space, &relative, bytes, before)?;
        self.tell_the_editor(&mut state, &whole, bytes);
        Ok(())
    }

    /// Puts the text she chose over the one whose hash is `before`, which goes into a version first. It is hers to do now: nothing waits
    /// for her typing.
    pub(super) fn put_her_choice(
        &self,
        space: &Directory,
        path: &str,
        before: &str,
        bytes: &[u8],
    ) -> Result<(), WriteError> {
        let relative = relative(path).ok_or(WriteError::Changed)?;
        self.version(Moment::Now);
        self.keep_before_arrival(space.path(), std::iter::once((path, bytes)));
        let (mut state, _files) = self.to_write(space, &[path])?;
        state.store.write_in(space, &relative, bytes, before)?;
        self.tell_the_editor(&mut state, &space.path().join(relative), bytes);
        Ok(())
    }

    /// Takes the file at `path` away, when it still holds the text whose hash is `before`.
    pub(super) fn take_away(
        &self,
        space: &Directory,
        path: &str,
        before: &str,
    ) -> Result<(), NotDone> {
        let relative = relative(path).ok_or(NotDone::Waits(LeftOut::NAME))?;
        let whole = space.path().join(relative);
        let (mut state, _files) = self.to_write(space, &[path])?;
        // On the phone a part she is not typing in goes, and the screen that had it says so.
        state.keeps_still(&whole, !self.phone)?;
        state.store.remove(&whole, before)?;
        clear_folders(space, path);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io;
    use std::path::Path;
    use std::time::Duration;

    use super::*;
    use crate::store::{hash, review};
    use crate::team::api::tests::tool_server::PART_1;
    use crate::team::api::tests::tool_server::PART_2;
    use crate::team::api::tests::tool_server::Test;
    use crate::team::api::tests::tool_server::WORK;
    use crate::writing::api::tests::outside_files::opened;
    use crate::writing::landing::notes_of;

    /// A step waits while the files of `work` are read, and is done afterwards.
    fn waits(work: &Directory, step: &(dyn Fn() -> bool + Sync)) -> io::Result<bool> {
        let reading = review::lock_at(work)?;
        Ok(std::thread::scope(|scope| {
            let step = scope.spawn(step);
            std::thread::sleep(Duration::from_millis(500));
            let waited = !step.is_finished();
            drop(reading);
            step.join().is_ok_and(|done| done && waited)
        }))
    }

    /// Whoever checks a work reads its files under their lock, and nothing changes them meanwhile: what a phone brings waits too.
    #[test]
    fn nothing_changes_in_a_work_while_its_files_are_read() -> Test {
        let run = opened()?;
        let (engine, space) = (&run.engine, Directory::open(run.space.path())?);
        let work = Directory::open(&run.space.path().join(WORK))?;
        let [part, other] = [PART_1, PART_2].map(|part| format!("{WORK}/{part}"));
        let (new, moved) = (format!("{WORK}/notes/new.md"), format!("{WORK}/moved.md"));
        let [was, other_was] = [&part, &other].map(|path| space.read(Path::new(path)));
        let (was, other_was) = (hash(&was?), hash(&other_was?));
        let notes = space.path().join(&notes_of(&part)[0]);
        fs::create_dir_all(notes.parent().ok_or("no folder")?)?;
        fs::write(&notes, "[]")?;
        let lands = || engine.land(&space, &new, None, b"New.").is_ok();
        let chosen = || engine.put_her_choice(&space, &part, &was, b"Hers.").is_ok();
        let follows = || !engine.bring_notes(&space, &part, &new).is_empty();
        let moves = || engine.take_to(&space, &other, &moved).is_ok();
        let goes = || engine.take_away(&space, &moved, &other_was).is_ok();
        let steps: [&(dyn Fn() -> bool + Sync); 5] = [&lands, &chosen, &follows, &moves, &goes];
        let waited: io::Result<Vec<bool>> =
            steps.into_iter().map(|step| waits(&work, step)).collect();
        assert_eq!(waited?, [true; 5]);
        Ok(())
    }
}
