//! What a sync writes, removes and moves on either side, one file at a time, and only when it may: nothing changes under words she is
//! typing, nothing is written over other bytes than the ones the sync read, and no file goes beside another of the same name but for
//! case or accents. Each is asked again at the moment of writing, under the lock her own saves take.

use crate::trouble_log::Heeded;
use std::io;
use std::path::Path;

use vivarium_core::normalize_name;

use super::super::{Engine, EngineEvent, Moment, State, lock};
use super::TYPING;
use crate::comments;
use crate::payload::OutsideChange;
use crate::store::{self, Directory, WriteError, hash, review};
use crate::sync::{LeftOut, Place, Spelling, relative, spelling};

/// Why something was not done: a reason she is told, or what the disk said.
#[derive(Debug)]
pub(crate) enum NotDone {
    Waits(&'static str),
    Failed(io::Error),
}

impl NotDone {
    /// The reason, for a side that goes on with the rest.
    pub(super) fn reason(&self) -> &'static str {
        match self {
            NotDone::Waits(reason) => reason,
            NotDone::Failed(_) => LeftOut::FAILED,
        }
    }
}

impl From<WriteError> for NotDone {
    fn from(error: WriteError) -> Self {
        match error {
            WriteError::Changed => NotDone::Waits(LeftOut::AGAIN),
            WriteError::Io(error) => error.into(),
        }
    }
}

impl From<io::Error> for NotDone {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::AlreadyExists => {
                NotDone::Waits(LeftOut::AGAIN)
            }
            _ => NotDone::Failed(error),
        }
    }
}

/// The work and the file inside it.
fn in_work(path: &str) -> Option<(&str, &str)> {
    path.split_once('/')
}

/// The files kept for a part in its work's hidden folder: its notes, where they are in the text and what was decided of them.
fn notes_of(path: &str) -> Vec<String> {
    let Some((work, file)) = in_work(path).filter(|_| path.ends_with(".md")) else {
        return Vec::new();
    };
    ["leaves", "comment-anchors", "comment-decisions"]
        .iter()
        .map(|folder| format!("{work}/.vivarium/{folder}/{file}.json"))
        .collect()
}

/// Has the files of a work that name a part by its place name it by its new one. Says which they are.
fn carry_references(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> Result<Vec<(String, String)>, NotDone> {
    let (Some((work, was)), Some((other, is))) = (in_work(from), in_work(to)) else {
        return Ok(Vec::new());
    };
    if work != other {
        return Ok(Vec::new());
    }
    let folder = space.path().join(work);
    follow_references(store, &folder, was, is)?;
    let dismissed = format!(".vivarium/{}", review::MENTION_DISMISSALS);
    let changed = [crate::tree::LOCATIONS, &dismissed];
    // The sync records them on the Mac with the rest, and nothing of it travels to make a version of it on the phone.
    store.versioned_paths(&folder, &changed.map(Path::new));
    let paths = changed.map(|file| format!("{work}/{file}"));
    Ok(paths.map(|path| (path.clone(), path)).into())
}

fn name_of(path: &Path) -> String {
    normalize_name(&path.to_string_lossy())
}

/// Whether `open` is `path` or is in it, whichever way each writes its case and its accents.
fn below(open: &Path, path: &Path) -> bool {
    Path::new(&name_of(open)).starts_with(name_of(path))
}

impl State {
    /// Whether what an editor holds open is at `path` or below it.
    fn has_open(&self, path: &Path) -> bool {
        let part = self.open.as_ref().map(|open| open.path.clone());
        let root = self.open_root.as_ref().map(crate::roots::OpenRoot::path);
        [part, root]
            .into_iter()
            .flatten()
            .any(|open| below(&open, path))
    }

    /// Whether she has typed lately in `path`: what she typed may not be in the file.
    pub(in crate::engine) fn typing_in(&self, path: &Path) -> bool {
        let document = self.space_open.as_ref().map(|open| open.at());
        self.store.typed_within(TYPING)
            && (self.has_open(path) || document.is_some_and(|open| below(open, path)))
    }

    /// Why `path` cannot change now: she is typing in it, or, for a file about to go from its place, it is open and the editor could
    /// not follow it.
    fn keeps_still(&self, path: &Path, goes: bool) -> Result<(), NotDone> {
        if self.typing_in(path) {
            Err(NotDone::Waits(LeftOut::TYPING))
        } else if goes && self.has_open(path) {
            Err(NotDone::Waits(LeftOut::OPEN))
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
            Err(NotDone::Waits(LeftOut::AGAIN))
        }
    }

    /// The part open in the editor is the same at its new place: what she writes next goes there.
    fn go_with_the_open_part(&mut self, space: &Directory, from: &str, to: &str) {
        let Some(open) = &mut self.open else { return };
        let was = format!("{}/{}", open.work_id, open.branch_id);
        if !below(Path::new(&was), Path::new(from)) {
            return;
        }
        let above = from.split('/').count();
        let below = was.split('/').skip(above);
        let now = std::iter::once(to).chain(below).collect::<Vec<_>>();
        if let Some((work, branch)) = in_work(&now.join("/")) {
            open.path = space.path().join(work).join(branch);
            (open.work_id, open.branch_id) = (work.to_owned(), branch.to_owned());
        }
    }

    /// The part open in the editor was written by the sync: the editor is told, and nothing says another program did it.
    fn written_by_the_sync(&mut self, path: &Path, now: String) -> Option<OutsideChange> {
        let open = self
            .open
            .as_ref()
            .filter(|open| name_of(&open.path) == name_of(path))?;
        let change = OutsideChange {
            work_id: open.work_id.clone(),
            branch_id: open.branch_id.clone(),
            modified_at: store::Stamp::of(path).ok()?.seconds(),
        };
        self.reported = Some(now);
        Some(change)
    }
}

impl Engine {
    /// Whether she has typed lately in `path`: what she typed may not be in the file.
    pub(in crate::engine) fn typing_in(&self, space: &Directory, path: &str) -> bool {
        lock(&self.state).typing_in(&space.path().join(path))
    }

    /// Why the file at `path` cannot be moved on the Mac now, when she has it open or is typing in it.
    pub(super) fn keeps_its_place(&self, space: &Directory, path: &str) -> Option<&'static str> {
        let state = lock(&self.state);
        let still = state.keeps_still(&space.path().join(path), true);
        still.err().map(|not_done| not_done.reason())
    }

    /// Remembers what the sync of the phone `of` could not move, in place of what its last one could not.
    pub(super) fn moves_wait(&self, of: &Path, places: &[Place]) {
        let mut moves: Vec<(String, String)> = places
            .iter()
            .map(|place| (place.mac.clone(), place.phone.clone()))
            .collect();
        // The files of a work's folder before the folder, whose name they are told by.
        moves.sort_by_key(|(from, _)| !from.contains('/'));
        lock(&self.state).to_move.insert(of.to_path_buf(), moves);
    }

    /// Moves what waited for her to close it. What cannot be moved now waits for the next sync.
    pub(in crate::engine) fn move_what_waited(&self) {
        if lock(&self.state).to_move.is_empty() {
            return;
        }
        let _one_at_a_time = lock(&self.recording);
        let moves = std::mem::take(&mut lock(&self.state).to_move);
        let space = self.root().and_then(|root| Ok(Directory::open(&root)?));
        let Ok(space) = space else { return };
        for (from, to) in moves.into_values().flatten() {
            self.take_to(&space, &from, &to)
                .noted("sync", "file-not-moved");
        }
    }

    /// The work and the part the editor holds open, where they are now: a sync may have taken the part to another place.
    pub fn open_place(&self) -> Option<(String, String)> {
        let state = lock(&self.state);
        let open = state.open.as_ref()?;
        Some((open.work_id.clone(), open.branch_id.clone()))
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
        let mut state = lock(&self.state);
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

    pub(in crate::engine) fn tell_the_editor(&self, state: &mut State, path: &Path, bytes: &[u8]) {
        if let Some(change) = state.written_by_the_sync(path, hash(bytes)) {
            let _ = self.events.send(EngineEvent::BranchChangedOutside(change));
        }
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
        let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
        // On the phone a part she is not typing in goes, and the screen that had it says so.
        state.keeps_still(&whole, !self.phone)?;
        state.store.remove(&whole, before)?;
        clear_folders(space, path);
        Ok(())
    }

    /// Whether `path` is a work's folder and the Mac's agents are at it. Never waited for: closing a work holds them while it records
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
    pub(super) fn take_to(
        &self,
        space: &Directory,
        from: &str,
        to: &str,
    ) -> Result<Vec<(String, String)>, NotDone> {
        if from != to && spelling(space, to) == Spelling::Exact {
            return Err(NotDone::Waits(LeftOut::AGAIN));
        }
        if self.serves(from) {
            return Err(NotDone::Waits(LeftOut::OPEN));
        }
        let mut state = lock(&self.state);
        // On the phone the editor follows the part (`open_place`).
        state.may_go(space, from, !self.phone)?;
        let mut hidden = join_notes(&mut state.store, space, from, to)?;
        hidden.extend(carry_notes(&mut state.store, space, from, to)?);
        hidden.extend(carry_references(&mut state.store, space, from, to)?);
        state.store.relocate(space, from, to)?;
        if from.contains('/') {
            clear_folders(space, from);
        }
        state.go_with_the_open_part(space, from, to);
        Ok(hidden)
    }

    /// Takes the notes a part left at its old place, when another app moved it, to the place it has now, beside the ones she wrote in it
    /// there. Says which files changed place, each with where it was.
    pub(super) fn bring_notes(
        &self,
        space: &Directory,
        from: &str,
        to: &str,
    ) -> Vec<(String, String)> {
        bring_notes_of(&mut lock(&self.state).store, space, from, to)
    }

    /// Finishes or undoes what a save or a move of files was doing when the app stopped, in every work, so that no file is missing
    /// from its place when the sync looks.
    pub(in crate::engine) fn settle_files(&self, space: &Directory) {
        let mut state = lock(&self.state);
        for (name, is_dir) in space.entries(Path::new("")).unwrap_or_default() {
            let path = space.path().join(&name);
            if !is_dir || name.to_str().is_none_or(|name| state.work(name).is_err()) {
                continue;
            }
            let Ok(work) = Directory::open(&path) else {
                continue;
            };
            let _files = review::lock_at(&work);
            store::recover_branch_move(&work).noted("work", "branch-move-recovery");
            store::restore_interrupted_saves(&path);
            state
                .store
                .recover_root_move(&work)
                .noted("work", "root-move-recovery");
        }
        store::drop_space_second_names(space.path());
    }
}

fn bring_notes_of(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> Vec<(String, String)> {
    // With another part at the old place, the notes there may be its own.
    let mut hidden = match spelling(space, from) {
        Spelling::Exact => Vec::new(),
        _ => join_notes(store, space, from, to).unwrap_or_default(),
    };
    hidden.extend(carry_notes(store, space, from, to).unwrap_or_default());
    hidden
}

/// Has everything that named a part by the place another program took it from find it at the one it has now: its notes, the
/// references to it, and the editor that has it open.
pub(in crate::engine) fn follow_part(state: &mut State, space: &Directory, from: &str, to: &str) {
    let _ = bring_notes_of(&mut state.store, space, from, to);
    carry_references(&mut state.store, space, from, to).noted("sync", "references-not-carried");
    state.go_with_the_open_part(space, from, to);
}

/// Removes the folders a part left empty inside its work's branches.
fn clear_folders(space: &Directory, path: &str) {
    if let Some((work, file)) = in_work(path)
        && let Some((top, _)) = file.split_once('/')
    {
        store::clear_emptied(space, path, &format!("{work}/{top}"));
    }
}

/// Puts the notes kept for a part with the ones there are already at its new place, and leaves none at the old one.
fn join_notes(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> io::Result<Vec<(String, String)>> {
    let there = |path: &String| spelling(space, path) == Spelling::Exact;
    let (was, is) = (notes_of(from), notes_of(to));
    // The two first are the notes and where they are in the text.
    let both = was.first().is_some_and(there) && is.iter().take(2).any(there);
    let (Some((work, branch)), Some((other, now))) = (in_work(from), in_work(to)) else {
        return Ok(Vec::new());
    };
    if !both || from == to {
        return Ok(Vec::new());
    }
    let open = |work: &str| Directory::open(&space.path().join(work));
    comments::join_notes(
        store,
        (&open(work)?, Path::new(branch)),
        (&open(other)?, Path::new(now)),
    )
    .map_err(|error| io::Error::other(error.to_string()))?;
    Ok(was.into_iter().zip(is).take(2).collect())
}

/// Takes the notes kept for a file to its new place, unless there are some there already.
fn carry_notes(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> io::Result<Vec<(String, String)>> {
    let mut carried = Vec::new();
    for (was, is) in notes_of(from).into_iter().zip(notes_of(to)) {
        let there = spelling(space, &was) == Spelling::Exact;
        if there && spelling(space, &is) != Spelling::Exact {
            store.relocate(space, &was, &is)?;
            carried.push((was, is));
        }
    }
    Ok(carried)
}

/// Makes the references to a part by its old place, and the names dismissed in it, say its new one.
fn follow_references(
    store: &mut store::Store,
    work: &Path,
    from: &str,
    to: &str,
) -> Result<(), NotDone> {
    let work = Directory::open(work)?;
    crate::tree::follow_references(store, &work, from, to).map_err(|error| match error {
        crate::error::EngineError::ExternalEditConflict => NotDone::Waits(LeftOut::AGAIN),
        error => NotDone::Failed(io::Error::other(error.to_string())),
    })
}
