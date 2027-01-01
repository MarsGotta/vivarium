//! What the engine does for a change somebody else brings, a sync, the copy in the cloud or another program: nothing changes under
//! words she is typing, the editor follows the part it has open and is told of what was written in it, and what waited for her to
//! close a file moves then. Each is asked again at the moment of writing, under the lock her own saves take.

use std::io;
use std::path::Path;
use std::sync::MutexGuard;

use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, State};
use crate::roots::OpenRoot;
use crate::store::places::Place;
use crate::store::spelling::{Spelling, spelling};
use crate::store::{self, Directory, Moment, hash, review};
use crate::writing::event::WritingEvent;
use crate::writing::landing::{
    NotDone, TYPING, below, bring_notes_of, carry_notes, carry_references, clear_folders, in_work,
    join_notes, name_of, why,
};
use crate::writing::payload::OutsideChange;

impl State {
    /// Whether what an editor holds open is at `path` or below it.
    fn has_open(&self, path: &Path) -> bool {
        let part = self.open.as_ref().map(|open| open.path().to_owned());
        let root = self.open_root.as_ref().map(OpenRoot::path);
        [part, root]
            .into_iter()
            .flatten()
            .any(|open| below(&open, path))
    }

    /// Whether she has typed lately in `path`: what she typed may not be in the file.
    pub(crate) fn typing_in(&self, path: &Path) -> bool {
        let document = self.space_open.as_ref().map(|open| open.at());
        self.store.typed_within(TYPING)
            && (self.has_open(path) || document.is_some_and(|open| below(open, path)))
    }

    /// Why `path` cannot change now: she is typing in it, or, for a file about to go from its place, it is open and the editor could
    /// not follow it.
    pub(crate) fn keeps_still(&self, path: &Path, goes: bool) -> Result<(), NotDone> {
        if self.typing_in(path) {
            Err(NotDone::Waits(why::TYPING))
        } else if goes && self.has_open(path) {
            Err(NotDone::Waits(why::OPEN))
        } else {
            Ok(())
        }
    }

    /// Why what is at `from` cannot go to another place now: she is at it, or another app took it elsewhere meanwhile, and its notes
    /// stay for whoever finds it.
    fn may_go(&self, space: &Directory, from: &str, on_the_mac: bool) -> Result<(), NotDone> {
        self.keeps_still(&space.path().join(from), on_the_mac)?;
        if spelling(space, from) == Spelling::Exact {
            Ok(())
        } else {
            Err(NotDone::Waits(why::AGAIN))
        }
    }

    /// The part open in the editor is the same at its new place: what she writes next goes there.
    fn go_with_the_open_part(&mut self, space: &Directory, from: &str, to: &str) {
        let Some(open) = &mut self.open else { return };
        let was = format!("{}/{}", open.work_id(), open.branch_id());
        if !below(Path::new(&was), Path::new(from)) {
            return;
        }
        let above = from.split('/').count();
        let below = was.split('/').skip(above);
        let now = std::iter::once(to).chain(below).collect::<Vec<_>>();
        if let Some((work, branch)) = in_work(&now.join("/")) {
            open.moved_to(&space.path().join(work), work, branch);
        }
    }

    /// The part open in the editor was written here: the editor is told, and nothing says another program did it.
    fn part_written_here(&mut self, path: &Path, now: String) -> Option<OutsideChange> {
        let open = self
            .open
            .as_mut()
            .filter(|open| name_of(open.path()) == name_of(path))?;
        Some(open.told_of(now, store::Stamp::of(path).ok()?))
    }
}

impl Engine {
    /// The state and the files of the works that `paths` are in, held together as every save of hers holds them: whoever checks a work
    /// reads all of it at one moment.
    pub(crate) fn to_write(
        &self,
        space: &Directory,
        paths: &[&str],
    ) -> io::Result<(MutexGuard<'_, State>, Vec<review::Files>)> {
        let state = self.state();
        let files = review::lock_works(space, paths)?;
        Ok((state, files))
    }

    /// Whether she has typed lately in `path`: what she typed may not be in the file.
    pub(crate) fn typing_in(&self, space: &Directory, path: &str) -> bool {
        self.state().typing_in(&space.path().join(path))
    }

    /// Remembers what the sync of the phone `of` could not move, in place of what its last one could not.
    pub(crate) fn moves_wait(&self, of: &Path, places: &[Place]) {
        let mut moves: Vec<(String, String)> = places
            .iter()
            .map(|place| (place.mac.clone(), place.phone.clone()))
            .collect();
        // The files of a work's folder before the folder, whose name they are told by.
        moves.sort_by_key(|(from, _)| !from.contains('/'));
        self.state().to_move.insert(of.to_path_buf(), moves);
    }

    /// Moves what waited for her to close it, and has a version say so. What cannot be moved now waits for the next sync.
    pub(crate) fn move_what_waited(&self) {
        if self.state().to_move.is_empty() {
            return;
        }
        let one_at_a_time = lock(&self.recording);
        let moves = std::mem::take(&mut self.state().to_move);
        let space = self.root().and_then(|root| Ok(Directory::open(&root)?));
        let Ok(space) = space else { return };
        for (from, to) in moves.into_values().flatten() {
            let moved = self.take_to(&space, &from, &to);
            if moved.noted("sync", "file-not-moved").is_some() {
                self.state().store.keep_move(&space, &from, &to);
            }
        }
        drop(one_at_a_time);
        self.version(Moment::Now);
    }

    /// The work and the part the editor holds open, where they are now: a sync may have taken the part to another place.
    pub fn open_place(&self) -> Option<(String, String)> {
        let state = self.state();
        let open = state.open.as_ref()?;
        Some((open.work_id().to_owned(), open.branch_id().to_owned()))
    }

    /// Tells the open part and the page of the open root of what was just written at `path`, when it is theirs.
    pub(crate) fn tell_the_editor(&self, state: &mut State, path: &Path, bytes: &[u8]) {
        if let Some(change) = state.part_written_here(path, hash(bytes)) {
            self.tell(WritingEvent::PartChangedOutside(change));
        }
        self.tell_the_page(state);
    }

    /// Whether `path` is a work's folder and the Mac's assistants are at it. Never waited for: closing a work holds them while it records
    /// a version, which a sync keeps from starting.
    fn serves(&self, path: &str) -> bool {
        if self.phone || path.contains('/') {
            return false;
        }
        let server = self.server.try_lock();
        server.map_or(true, |server| server.has(path))
    }

    /// Takes a file, or a work's folder, from one place to another with what hangs from it: a part's notes, and the references to it
    /// by its old place. Says which hidden files changed, each with where it was.
    pub(crate) fn take_to(
        &self,
        space: &Directory,
        from: &str,
        to: &str,
    ) -> Result<Vec<(String, String)>, NotDone> {
        if from != to && spelling(space, to) == Spelling::Exact {
            return Err(NotDone::Waits(why::AGAIN));
        }
        if self.serves(from) {
            return Err(NotDone::Waits(why::OPEN));
        }
        let mut state = self.state();
        // On the phone the editor follows the part (`open_place`).
        state.may_go(space, from, !self.phone)?;
        // It holds the files by itself.
        let mut hidden = join_notes(&mut state.store, space, from, to)?;
        let _files = review::lock_works(space, &[from, to])?;
        hidden.extend(carry_notes(&mut state.store, space, from, to)?);
        hidden.extend(carry_references(&mut state.store, space, from, to)?);
        state.store.relocate(space, from, to)?;
        clear_folders(space, from);
        state.go_with_the_open_part(space, from, to);
        Ok(hidden)
    }

    /// Takes the notes a part left at its old place, when another app moved it, to the place it has now, beside the ones she wrote in it
    /// there. Says which files changed place, each with where it was.
    pub(crate) fn bring_notes(
        &self,
        space: &Directory,
        from: &str,
        to: &str,
    ) -> Vec<(String, String)> {
        bring_notes_of(&mut self.state().store, space, from, to)
    }
}

/// Has everything that named a part by the place another program took it from find it at the one it has now: its notes, the
/// references to it, and the editor that has it open.
pub(crate) fn follow_part(state: &mut State, space: &Directory, from: &str, to: &str) {
    bring_notes_of(&mut state.store, space, from, to);
    let _files = review::lock_works(space, &[from, to]);
    carry_references(&mut state.store, space, from, to).noted("sync", "references-not-carried");
    state.go_with_the_open_part(space, from, to);
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::base::trouble_log;
    use crate::team::api::tests::tool_server::PART_2;
    use crate::team::api::tests::tool_server::Test;
    use crate::team::api::tests::tool_server::WORK;
    use crate::writing::api::tests::outside_files::opened;
    use crate::writing::landing::notes_of;

    /// The part is at its new place all the same, and what was not carried is in the record.
    #[test]
    fn notes_that_cannot_follow_their_part_are_noted() -> Test {
        let run = opened()?;
        let space = Directory::open(run.space.path())?;
        let (from, to) = (format!("{WORK}/{PART_2}"), format!("{WORK}/moved.md"));
        let notes = run.space.path().join(&notes_of(&from)[0]);
        let folder = notes.parent().ok_or("no folder")?;
        fs::create_dir_all(folder)?;
        fs::write(&notes, "[]")?;
        fs::rename(run.space.path().join(&from), run.space.path().join(&to))?;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o500))?;

        follow_part(&mut run.engine.state(), &space, &from, &to);

        fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
        assert!(notes.exists());
        let said = trouble_log::heard();
        assert!(said.iter().any(|line| line.contains("notes-not-carried")));
        Ok(())
    }
}
