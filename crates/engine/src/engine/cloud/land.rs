//! Taking in what the copy brought: the files are written first, through the store and only over the bytes the join read, and then one
//! commit joins both histories. A join that is cut is made again: what was written is the same on both sides by then.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// What a join would write, not written yet: each path with its bytes.
type Unkept = Vec<(String, Vec<u8>)>;

use super::super::{Engine, EngineEvent, State, lock};
use super::CloudIncoming;
use super::round::{Turn, Turning};
use crate::store::cloud::{self, Disk, Join, Landing, Side, Unwritten, Waiting};
use crate::store::{self, Directory, HeldHistory, hash};

/// What a test has happen between one step of a landing and the next.
#[cfg(not(test))]
fn meanwhile(_space: &Directory) {}

#[cfg(test)]
thread_local! {
    /// A file a test saves while a landing writes: its path in the space and its text.
    pub(crate) static MEANWHILE: std::cell::RefCell<Option<(String, String)>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) type During = (&'static str, Box<dyn FnOnce()>);

#[cfg(test)]
thread_local! {
    /// Something a test has happen at one point of a turn: «found», «landing», «record» or «send».
    pub(crate) static DURING: std::cell::RefCell<Option<During>> = const { std::cell::RefCell::new(None) };
}

#[cfg(not(test))]
pub(super) fn during(_point: &str) {}

#[cfg(test)]
pub(super) fn during(point: &str) {
    let due = DURING.with_borrow_mut(|held| held.take_if(|(at, _)| *at == point));
    if let Some((_, does)) = due {
        does();
    }
}

#[cfg(test)]
fn meanwhile(space: &Directory) {
    during("landing");
    if let Some((path, text)) = MEANWHILE.take() {
        drop(std::fs::write(space.path().join(path), text));
    }
}

/// A step of a landing that a test can have fail, as a full disk or a killed app would.
#[cfg(not(test))]
fn cut_here() -> Option<()> {
    Some(())
}

#[cfg(test)]
thread_local! {
    /// How many steps of landings are still taken before one fails; none when nothing is cut.
    pub(crate) static STEPS_LEFT: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn cut_here() -> Option<()> {
    match STEPS_LEFT.get() {
        Some(0) => None,
        left => {
            STEPS_LEFT.set(left.map(|left| left - 1));
            Some(())
        }
    }
}

/// Whether the file a rename of only the spelling takes away has been moved already, on a volume that tells the two apart,
/// and whether what is there is what the join read or what it writes: written already, when a landing is finished after a cut.
fn already_there(space: &Directory, gone: &Side, new: &Side) -> (bool, bool) {
    let read = |path: &str| space.read(Path::new(path)).ok();
    let current = read(&gone.path);
    let moved = current.is_none() && [&gone.was, &new.now].contains(&&read(&new.path));
    (moved, moved || current == gone.was || current == new.now)
}

/// Who made a version of the copy, and when.
pub(super) fn made_by(git: &store::Git, commit: &str) -> (Option<String>, u32) {
    let format = "--format=%ct%x00%(trailers:key=Vivarium-Device,valueonly)";
    let told = git
        .read(&["log", "-1", format, commit], &[])
        .unwrap_or_default();
    let told = String::from_utf8_lossy(&told);
    let (at, device) = told.split_once('\0').unwrap_or_default();
    (
        device.lines().next().map(cloud::shown),
        at.parse().unwrap_or(0),
    )
}

fn identity(space: &Directory, side: &Side) -> Option<(u64, u64)> {
    store::cloud_identity_at(space.path(), &side.path)
}

/// The files the join takes away and the ones it writes that are one file to the volume: the same name, spelled another way.
fn respelt<'a>(space: &Directory, writes: &'a [Side]) -> Vec<(&'a Side, &'a Side)> {
    let gone = writes.iter().filter(|side| side.now.is_none());
    gone.filter_map(|gone| {
        let here = identity(space, gone)?;
        let new = writes.iter().find(|side| {
            side.was.is_none() && side.now.is_some() && identity(space, side) == Some(here)
        })?;
        Some((gone, new))
    })
    .collect()
}

/// Whether every file the join writes still holds what the join read, and none is one she is typing in.
fn may_write(engine: &Engine, space: &Directory, writes: &[Side]) -> bool {
    writes
        .iter()
        .all(|side| cloud::as_expected(space, side, writes) && !engine.typing_in(space, &side.path))
}

/// The version held here and the one of it that goes to the copy.
fn what_goes(turning: &mut Turning<'_>, held: &HeldHistory) -> Result<(String, String), Turn> {
    let ours = held.at().ok_or(Turn::Failed)?.to_owned();
    let image = cloud::image(turning.root, &ours);
    Ok((ours, image.ok_or(Turn::Failed)?))
}

/// What the join would write, by path.
fn contents(join: &Join) -> Unkept {
    let writes = join.writes.iter();
    writes
        .filter_map(|side| Some((side.path.clone(), side.now.clone()?)))
        .collect()
}

/// What joining these versions comes to, and the name of the other side's device.
fn decided(
    turning: &Turning<'_>,
    git: &store::Git,
    versions: [Option<&str>; 3],
) -> Result<(Join, String), Turn> {
    let (device, at) = made_by(git, versions[2].ok_or(Turn::Failed)?);
    let asker = cloud::Asker {
        name: &turning.settings.device_name,
        id: &turning.settings.device_id,
    };
    let join = cloud::join(git, versions, (device.clone(), at), asker).ok_or(Turn::Failed)?;
    Ok((
        join,
        device.unwrap_or_else(|| "otro dispositivo".to_owned()),
    ))
}

/// Why a file of a join was not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Missed {
    /// It holds something else than the join read: hers, saved or being typed meanwhile.
    Changed,
    /// The folder does not take it.
    Stuck,
    /// Git could not say what is there.
    Untold,
}

impl From<store::WriteError> for Missed {
    fn from(error: store::WriteError) -> Self {
        match error {
            store::WriteError::Changed => Missed::Changed,
            _ => Missed::Stuck,
        }
    }
}

/// What each renamed file held when it was renamed, by its new name.
type Renamed<'a> = BTreeMap<&'a str, Option<&'a Vec<u8>>>;

/// Whether the disk still has what was noted of a file it did not take. With no id for what it holds, the note says nothing:
/// the turn fails and it stays as it is.
fn noted(space: &Directory, waits: Option<&Unwritten>, disk: &Disk) -> Result<bool, Missed> {
    let git = store::cloud_git(space.path());
    waits.map_or(Ok(false), |waits| {
        waits.still(&git, disk).ok_or(Missed::Untold)
    })
}

impl Engine {
    /// Writes one side of the join over what the join read, and over nothing else: `was` is what the file has to hold, unless it
    /// holds what is written already.
    pub(super) fn write_side(
        &self,
        space: &Directory,
        side: &Side,
        was: Option<&Vec<u8>>,
        waiting: &Waiting,
    ) -> Result<(), Missed> {
        // A note of a landing is a file on the disk, and is not obeyed about where no copy of hers writes.
        if side.carried || !cloud::uploads(&side.path) {
            return Ok(());
        }
        let relative = Path::new(&side.path);
        let whole = space.path().join(relative);
        // Looked at under the lock every save of hers takes.
        let mut state = lock(&self.state);
        let disk = Disk::of(space, &side.path);
        if disk.says(side.now.as_ref()) {
            return Ok(());
        }
        // Something that is there and cannot be read is not taken for nothing.
        if disk == Disk::Other {
            return Err(Missed::Stuck);
        }
        let noted = noted(space, waiting.get(&side.path), &disk)?;
        if (!disk.says(was) && !noted) || state.typing_in(&whole) {
            return Err(Missed::Changed);
        }
        let before = match &disk {
            Disk::Holds(bytes) => Some(hash(bytes)),
            _ => None,
        };
        self.put_side(&mut state, space, side, before)
    }

    /// Puts what the join decided in a file that holds what the join read.
    fn put_side(
        &self,
        state: &mut State,
        space: &Directory,
        side: &Side,
        before: Option<String>,
    ) -> Result<(), Missed> {
        let relative = Path::new(&side.path);
        let whole = space.path().join(relative);
        match &side.now {
            Some(bytes) => {
                let parent = space.parent_of(relative, true);
                parent.map_err(|_| Missed::Stuck)?;
                let written = state
                    .store
                    .write_proposal(space, relative, bytes, before.as_deref());
                written?;
                self.tell_the_editor(state, &whole, bytes);
            }
            None => {
                let before = before.ok_or(Missed::Changed)?;
                state.store.remove(&whole, &before)?;
            }
        }
        Ok(())
    }

    /// Writes what the join decided. A name that changes only how it is spelled is renamed, then what is new or changed is
    /// written, and what goes is taken away last: a cut at any step leaves each text at least once.
    fn write_join(&self, space: &Directory, join: &Join) -> Result<(), Turn> {
        let root = space.path();
        let mut waiting = cloud::unwritten(root).map_err(|_| Turn::Failed)?;
        let renamed = self.rename_respelt(space, &join.writes)?;
        let written = join.writes.iter().filter(|side| side.now.is_some());
        for side in written.clone() {
            cut_here().ok_or(Turn::Failed)?;
            meanwhile(space);
            let was = renamed.get(side.path.as_str()).copied();
            self.write_or_note(space, side, was.unwrap_or(side.was.as_ref()), &mut waiting)?;
        }
        let new: Vec<_> = written.filter_map(|side| identity(space, side)).collect();
        for side in join.writes.iter().filter(|side| side.now.is_none()) {
            cut_here().ok_or(Turn::Failed)?;
            meanwhile(space);
            // Already renamed to what was written.
            if !identity(space, side).is_some_and(|gone| new.contains(&gone)) {
                self.write_or_note(space, side, side.was.as_ref(), &mut waiting)?;
            }
        }
        // Before the version that holds what the disk does not.
        cloud::save_unwritten(root, &waiting).map_err(|_| Turn::Failed)
    }

    /// Writes one file of a join. One the folder does not take stops nothing else: it is noted, to be tried again.
    fn write_or_note(
        &self,
        space: &Directory,
        side: &Side,
        was: Option<&Vec<u8>>,
        waiting: &mut Waiting,
    ) -> Result<(), Turn> {
        match self.write_side(space, side, was, waiting) {
            Ok(()) => {
                waiting.remove(&side.path);
                Ok(())
            }
            // The next turn joins again with what is there.
            Err(Missed::Changed) => Err(Turn::Later),
            Err(Missed::Untold) => Err(Turn::Failed),
            Err(Missed::Stuck) => {
                let git = store::cloud_git(space.path());
                let disk = Disk::of(space, &side.path);
                let waits =
                    Unwritten::noting(&git, &disk, side.now.as_ref()).ok_or(Turn::Failed)?;
                waiting.insert(side.path.clone(), waits);
                Ok(())
            }
        }
    }

    fn rename_respelt<'a>(
        &self,
        space: &Directory,
        writes: &'a [Side],
    ) -> Result<Renamed<'a>, Turn> {
        let mut renamed = Renamed::new();
        for (gone, new) in respelt(space, writes) {
            if !(cloud::uploads(&gone.path) && cloud::uploads(&new.path)) {
                continue;
            }
            cut_here().ok_or(Turn::Failed)?;
            meanwhile(space);
            let mut state = lock(&self.state);
            let (moved, ours) = already_there(space, gone, new);
            if !ours || state.typing_in(&space.path().join(&gone.path)) {
                return Err(Turn::Later);
            }
            if !moved {
                let relocated = state.store.relocate(space, &gone.path, &new.path);
                relocated.map_err(|_| Turn::Failed)?;
            }
            renamed.insert(new.path.as_str(), gone.was.as_ref());
        }
        Ok(renamed)
    }

    /// Brings what the copy holds and joins it with what is here.
    pub(super) fn take_from_copy(&self, turning: &mut Turning<'_>) -> Result<(), Turn> {
        if turning.find()?.is_none() {
            return Ok(());
        }
        during("found");
        let git = store::cloud_git(turning.root);
        let had = cloud::commit_at(&git, cloud::TRACKED);
        turning.fetch()?;
        self.say_what_comes(&git, had.as_deref());
        let root = turning.root;
        // Held only while writing: nothing that talks to the copy keeps her from opening another space.
        let _stays_open = self.keep_space_open();
        if self.root().ok().as_deref() != Some(root) {
            return Err(Turn::Later);
        }
        let theirs = cloud::commit_at(&git, cloud::TRACKED).ok_or(Turn::Failed)?;
        self.join_what_came(turning, &git, theirs)
    }

    /// Says how much another device made since this one last looked, and who made the newest.
    fn say_what_comes(&self, git: &store::Git, had: Option<&str>) {
        let Some(new) = cloud::commit_at(git, cloud::TRACKED) else {
            return;
        };
        let changes = cloud::brought(git, had, &new).len();
        if changes == 0 {
            return;
        }
        let (device, at) = made_by(git, &new);
        lock(&self.cloud.inner).incoming = Some(CloudIncoming {
            changes: u32::try_from(changes).unwrap_or(u32::MAX),
            device,
            at,
        });
        self.turn_is(None, Turn::Running(None));
    }

    /// Writes the files of the join and records it, while nothing else records.
    fn join_what_came(
        &self,
        turning: &mut Turning<'_>,
        git: &store::Git,
        theirs: String,
    ) -> Result<(), Turn> {
        let _one_at_a_time = lock(&self.recording);
        // A join that would convert roots for the first time keeps their version first, which needs
        // the history free, and is then made again.
        if let Some(join) = self.join_once(turning, git, theirs.clone())? {
            let came = join.iter().map(|(path, bytes)| (path.as_str(), &bytes[..]));
            self.keep_before_arrival(turning.root, came);
            self.join_once(turning, git, theirs)?;
        }
        Ok(())
    }

    /// The join itself; what it would write that converts roots, when it wrote nothing for that.
    fn join_once(
        &self,
        turning: &mut Turning<'_>,
        git: &store::Git,
        theirs: String,
    ) -> Result<Option<Unkept>, Turn> {
        let root = turning.root;
        let space = Directory::open(root).map_err(|_| Turn::Failed)?;
        self.settle_files(&space);
        store::recover_history(root);
        let held = store::hold_history(root).flatten().ok_or(Turn::Later)?;
        let (ours, image) = what_goes(turning, &held)?;
        if cloud::holds_commit(git, &image, &theirs) {
            return Ok(None);
        }
        let base = cloud::merge_base(git, &image, &theirs);
        let behind = base.as_deref() == Some(ours.as_str());
        let versions = [base.as_deref(), Some(&ours), Some(&theirs)];
        let (join, device) = decided(turning, git, versions)?;
        let writes = contents(&join);
        if self.would_first_convert(root, &writes) {
            return Ok(Some(writes));
        }
        if !may_write(self, &space, &join.writes) {
            return Err(Turn::Later);
        }
        let landing = Landing {
            ahead: behind && !join.anew,
            ours,
            theirs,
            device,
            join,
        };
        cloud::save_landing(root, &landing).map_err(|_| Turn::Failed)?;
        self.finish(&space, held, landing).map(|()| None)
    }

    /// Finishes a landing that was cut, before anything reads the folder as hers. One whose files she changed since is let go:
    /// the next join reads what is there.
    pub(super) fn finish_landing(&self, root: &Path) -> Result<(), Turn> {
        let _stays_open = self.keep_space_open();
        let Some(mut landing) = cloud::landing(root) else {
            return Ok(());
        };
        let _one_at_a_time = lock(&self.recording);
        let space = Directory::open(root).map_err(|_| Turn::Failed)?;
        self.settle_files(&space);
        store::recover_history(root);
        let held = store::hold_history(root).flatten().ok_or(Turn::Later)?;
        let writes = &landing.join.writes;
        let known = cloud::commit_at(&store::cloud_git(root), &landing.theirs).is_some();
        if !known
            || !writes
                .iter()
                .all(|side| cloud::as_expected(&space, side, writes))
        {
            cloud::drop_landing(root);
            return Ok(());
        }
        if !may_write(self, &space, writes) {
            return Err(Turn::Later);
        }
        landing.ahead &= held.at() == Some(landing.ours.as_str());
        self.finish(&space, held, landing)
    }

    fn finish(&self, space: &Directory, held: HeldHistory, landing: Landing) -> Result<(), Turn> {
        let root = space.path();
        self.write_join(space, &landing.join).inspect_err(|turn| {
            // What was saved meanwhile is hers: nothing of this landing is written over it, now or later.
            if *turn == Turn::Later {
                cloud::drop_landing(root);
            }
        })?;
        let join = &landing.join;
        let kept: Vec<&str> = join
            .questions
            .iter()
            .filter(|question| question.theirs.is_some())
            .map(|question| question.path.as_str())
            .collect();
        let written: Vec<_> = join
            .writes
            .iter()
            .map(|side| (side.path.clone(), side.now.clone().map(Arc::new)))
            .collect();
        let theirs = store::Theirs {
            commit: &landing.theirs,
            ahead: landing.ahead,
            device: &landing.device,
            kept: &kept,
        };
        cut_here().ok_or(Turn::Failed)?;
        store::record_join(root, held, &theirs, &written).ok_or(Turn::Later)?;
        cloud::drop_landing(root);
        self.came_from_the_copy(&landing.device, &join.writes);
        Ok(())
    }

    /// Tells the screens what came, and lets the library forget a tree that went.
    fn came_from_the_copy(&self, device: &str, writes: &[Side]) {
        for side in writes.iter().filter(|side| side.now.is_none()) {
            if let Some(folder) = side
                .path
                .strip_suffix("/index.md")
                .filter(|folder| !folder.contains('/'))
            {
                self.forget_missing_work(folder);
            }
        }
        // A phone's screens ask how much has arrived, to know that what they read is old.
        if self.phone {
            self.arrived();
        }
        let _ = self.events.send(EngineEvent::VersionsChanged);
        let _ = self.events.send(EngineEvent::CloudArrived {
            device: device.to_owned(),
            paths: writes.iter().map(|side| side.path.clone()).collect(),
        });
    }
}
