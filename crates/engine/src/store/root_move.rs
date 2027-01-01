use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, RenameFlags, renameat_with, unlinkat};
use serde::{Deserialize, Serialize};
use vivarium_core::split;

use super::assets::{self, AssetsMove};
use super::{
    Change, Directory, SavedFile, Store, WriteError, create_new, destination, directory,
    discard_written, hash, refused, still_holds, write_stamped,
};
use crate::base::trouble_log::Heeded;

const JOURNAL: &str = ".vivarium/tmp/root-move.json";

#[derive(Serialize, Deserialize)]
struct RootMove {
    from: PathBuf,
    to: PathBuf,
    base: String,
    front: String,
    /// The text after the header, when the move changes it too (the media lines of a root's text follow their folder); a journal from
    /// before has none, and the text the file holds stays.
    #[serde(default)]
    body: Option<String>,
    target: String,
    stub: String,
    /// Whether the root's folder of pictures goes with it. A move that stops once the root is in its new place and before its
    /// pictures are carries them when the work opens again. A journal from before has none.
    #[serde(default)]
    pictures: bool,
}

/// A root's folder of pictures that goes with it: the checked changes that carry it, and the folder carried.
pub(crate) type Pictures<'a> = (&'a [Change], &'a AssetsMove);

impl Store {
    /// Exchanges the original root with a redirect, then applies the metadata at its new path, then carries its folder of
    /// pictures. The three are one journalled step: a move that stops anywhere in it is finished, or undone when the root never
    /// left, the next time the work opens.
    pub(crate) fn relocate_root(
        &mut self,
        work: &Directory,
        (from, to): (&Path, &Path),
        base: &str,
        (moved, stub): (String, String),
        pictures: Option<Pictures<'_>>,
    ) -> Result<(), WriteError> {
        let pending = RootMove {
            from: from.to_owned(),
            to: to.to_owned(),
            base: base.to_owned(),
            front: split(&moved).front.to_owned(),
            body: Some(split(&moved).body.to_owned()),
            target: hash(moved.as_bytes()),
            stub,
            pictures: pictures.is_some(),
        };
        let (old_dir, old_name) = destination(work, from, false)?;
        let (new_dir, new_name) = destination(work, to, false)?;
        still_holds(old_dir.as_fd(), old_name, base)?;
        pending.stage(work)?;
        let from_proof = self.review_write(&work.path().join(from));
        let to_proof = self.review_write(&work.path().join(to));
        let old = (old_dir.as_fd(), old_name);
        let new = (new_dir.as_fd(), new_name);
        if let Err(error) = pending.exchange(old, new) {
            self.recover_root_move(work)
                .noted("work", "root-move-recovery");
            return Err(error);
        }
        let saved = pending.finish(new)?;
        self.remember_write(
            SavedFile::new(&work.path().join(from), pending.stub.into_bytes()),
            from_proof,
        );
        self.remember_write(SavedFile::new(&work.path().join(to), saved), to_proof);
        // A refusal keeps the journal: the next opening tries the pictures once more.
        self.carry_pictures(work, pictures)?;
        clear_journal(work)?;
        Ok(())
    }

    /// Carries the root's folder of pictures once the root is in its new place, and clears the folders it leaves.
    fn carry_pictures(
        &mut self,
        work: &Directory,
        pictures: Option<Pictures<'_>>,
    ) -> Result<(), WriteError> {
        stop_point()?;
        if let Some((changes, folder)) = pictures {
            self.reorder(work, changes)?;
            assets::clear_emptied(work.path(), std::slice::from_ref(folder));
        }
        Ok(())
    }

    /// The redirect at the source distinguishes a completed exchange from a reservation. A root that is in its new place takes
    /// the pictures a stopped move left in its old folder.
    ///
    /// The journal is settled once, whatever that finds, and then cleared, so that it never holds back a later move. What
    /// cannot be finished is left as it is: a root that is gone from its new place (deleted, or its group taken away) has
    /// nothing to finish, and its pictures stay where they are. Nothing is ever deleted here.
    pub(crate) fn recover_root_move(&mut self, work: &Directory) -> Result<(), WriteError> {
        let pending = match RootMove::read(work) {
            Ok(Some(pending)) => pending,
            Ok(None) => return Ok(()),
            // A journal that cannot be read tells nothing to act on.
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                return clear_journal(work).map_err(WriteError::from);
            }
            Err(error) => return Err(error.into()),
        };
        if let Ok(Some(saved)) = pending.recover(work) {
            self.remember(SavedFile::new(
                &work.path().join(&pending.from),
                pending.stub.clone().into_bytes(),
            ));
            self.remember(SavedFile::new(&work.path().join(&pending.to), saved));
        }
        // The pictures follow a root that left its place and is in its new one, even changed there since.
        if pending.pictures && pending.left(work) && pending.arrived(work) {
            self.carry_left_pictures(work, &pending);
        }
        clear_journal(work)?;
        Ok(())
    }

    /// Carries what is still in the old folder of pictures of a root that is in its new place. A folder that cannot go (its place
    /// holds something, it is too big, a picture changed while it was read) stays where it is: its paths then lead nowhere, and
    /// nothing is lost.
    fn carry_left_pictures(&mut self, work: &Directory, pending: &RootMove) {
        let (Some(from), Some(to)) = (pending.from.to_str(), pending.to.to_str()) else {
            return;
        };
        // A carry that was undone halfway is undone wholly first, and the empty folders it made at the new place go.
        if super::reorder::recover(work).is_err() {
            return;
        }
        if let Some(new) = vivarium_core::assets_folder(to).map(PathBuf::from)
            && std::fs::symlink_metadata(work.path().join(&new)).is_ok_and(|meta| meta.is_dir())
        {
            let empty = AssetsMove {
                from: new.clone(),
                to: new,
            };
            assets::clear_emptied(work.path(), &[empty]);
        }
        let mut changes = Vec::new();
        if let Ok(Some(folder)) = assets::carry(work, (from, to), &mut changes)
            && self.reorder(work, &changes).is_ok()
        {
            assets::clear_emptied(work.path(), &[folder]);
        }
    }
}

#[cfg(test)]
thread_local! {
    /// Stops a root's move once the root is in its new place and before its pictures follow, as a crash there would.
    static STOP_AFTER_THE_ROOT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes the next root moves on this thread stop once the root is in its new place, as a crash there would.
#[cfg(test)]
pub(crate) fn stop_after_the_root(stop: bool) {
    STOP_AFTER_THE_ROOT.with(|cell| cell.set(stop));
}

#[cfg(test)]
fn stop_point() -> Result<(), WriteError> {
    if STOP_AFTER_THE_ROOT.with(std::cell::Cell::get) {
        return Err(io::Error::other("stopped after the root").into());
    }
    Ok(())
}

#[cfg(not(test))]
fn stop_point() -> Result<(), WriteError> {
    Ok(())
}

impl RootMove {
    fn read(work: &Directory) -> io::Result<Option<Self>> {
        match work.read(Path::new(JOURNAL)) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn recover(&self, work: &Directory) -> Result<Option<Vec<u8>>, WriteError> {
        let (old_dir, old_name) = root_destination(work, &self.from)?;
        let (new_dir, new_name) = root_destination(work, &self.to)?;
        let redirect = hash(self.stub.as_bytes());
        if still_holds(old_dir.as_fd(), old_name, &redirect).is_ok() {
            return match self.finish((new_dir.as_fd(), new_name)) {
                Ok(saved) => Ok(Some(saved)),
                Err(WriteError::Changed) => Ok(None),
                Err(error) => Err(error),
            };
        }
        if still_holds(new_dir.as_fd(), new_name, &redirect).is_ok() {
            discard_written(new_dir.as_fd(), new_name, &redirect)?;
        }
        Ok(None)
    }

    /// Whether the root left its old place: the redirect is there now.
    fn left(&self, work: &Directory) -> bool {
        root_destination(work, &self.from).is_ok_and(|(dir, name)| {
            still_holds(dir.as_fd(), name, &hash(self.stub.as_bytes())).is_ok()
        })
    }

    /// Whether a file is at the root's new place: one the pictures can follow.
    fn arrived(&self, work: &Directory) -> bool {
        work.open_regular(&self.to).is_ok()
    }

    fn stage(&self, work: &Directory) -> Result<(), WriteError> {
        let (dir, name) = destination(work, Path::new(JOURNAL), true)?;
        let bytes = serde_json::to_vec(self).map_err(io::Error::other)?;
        create_new(dir.as_fd(), name, &bytes)?;
        dir.sync_all()?;
        Ok(())
    }

    fn exchange(
        &self,
        (old_dir, old_name): (BorrowedFd<'_>, &Path),
        (new_dir, new_name): (BorrowedFd<'_>, &Path),
    ) -> Result<(), WriteError> {
        let redirect = hash(self.stub.as_bytes());
        match create_new(new_dir, new_name, self.stub.as_bytes()) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                still_holds(new_dir, new_name, &redirect)?;
            }
            Err(error) => return Err(error.into()),
        }
        still_holds(old_dir, old_name, &self.base)?;
        still_holds(new_dir, new_name, &redirect)?;
        let swap = || {
            renameat_with(old_dir, old_name, new_dir, new_name, RenameFlags::EXCHANGE)
                .map_err(refused)
        };
        swap()?;
        let verified = still_holds(old_dir, old_name, &redirect)
            .and_then(|()| still_holds(new_dir, new_name, &self.base));
        if verified.is_err() {
            swap()?;
        }
        verified
    }

    fn finish(&self, (dir, name): (BorrowedFd<'_>, &Path)) -> Result<Vec<u8>, WriteError> {
        let bytes = directory::read_file(dir, name)?;
        let revision = hash(&bytes);
        if revision == self.target {
            return Ok(bytes);
        }
        if revision != self.base {
            return Err(WriteError::Changed);
        }
        let source = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
        let parts = split(source);
        let moved = format!(
            "{}{}{}",
            parts.bom,
            self.front,
            self.body.as_deref().unwrap_or(parts.body)
        )
        .into_bytes();
        if hash(&moved) != self.target {
            return Err(io::Error::other("invalid root move metadata").into());
        }
        write_stamped(dir, name, &moved, &self.base)?;
        Ok(moved)
    }
}

fn root_destination<'a>(work: &Directory, path: &'a Path) -> io::Result<(std::fs::File, &'a Path)> {
    if !path.starts_with("roots") || path.extension().is_none_or(|ext| ext != "md") {
        return Err(io::Error::other("invalid root move path"));
    }
    destination(work, path, false)
}

fn clear_journal(work: &Directory) -> io::Result<()> {
    let (parent, name) = destination(work, Path::new(JOURNAL), false)?;
    unlinkat(&parent, name, AtFlags::empty())?;
    parent.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Moment;

    const FROM: &str = "roots/terms/paper.md";
    const TO: &str = "roots/terms/materials/paper.md";
    const ORIGINAL: &str = "---\ntype: Term\nresource: ./source.md\n---\n\nPaper.";
    const FRONT: &str = "---\ntype: Term\nresource: /roots/terms/source.md\n---\n";
    const STUB: &str = "---\ntype: Term\nstatus: deprecated\nsuperseded_by: /roots/terms/materials/paper.md\n---\n";

    fn stage(work: &Directory) -> Result<RootMove, WriteError> {
        let pending = RootMove {
            from: FROM.into(),
            to: TO.into(),
            base: hash(ORIGINAL.as_bytes()),
            front: FRONT.to_owned(),
            body: None,
            target: hash(format!("{FRONT}\nPaper.").as_bytes()),
            stub: STUB.to_owned(),
            pictures: false,
        };
        let (old_dir, old_name) = destination(work, Path::new(FROM), true)?;
        create_new(old_dir.as_fd(), old_name, ORIGINAL.as_bytes())?;
        let (new_dir, new_name) = destination(work, Path::new(TO), true)?;
        pending.stage(work)?;
        create_new(new_dir.as_fd(), new_name, STUB.as_bytes())?;
        Ok(pending)
    }

    #[test]
    fn rename_6_an_interruption_before_exchange_leaves_the_original_root_intact()
    -> Result<(), WriteError> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        stage(&work)?;

        let mut store = Store::default();
        store.recover_root_move(&work)?;

        assert_eq!(work.read(Path::new(FROM))?, ORIGINAL.as_bytes());
        assert_eq!(
            work.read(Path::new(TO)).err().map(|error| error.kind()),
            Some(io::ErrorKind::NotFound)
        );
        assert!(store.take(Moment::Now).is_none());
        Ok(())
    }

    #[test]
    fn rename_6_an_interruption_after_exchange_finishes_metadata_and_queues_both_paths()
    -> Result<(), WriteError> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let pending = stage(&work)?;
        exchange(&work, &pending)?;
        assert_eq!(work.read(Path::new(TO))?, ORIGINAL.as_bytes());

        let mut store = Store::default();
        store.recover_root_move(&work)?;

        assert_eq!(work.read(Path::new(FROM))?, STUB.as_bytes());
        let target = format!("{FRONT}\nPaper.").into_bytes();
        assert_eq!(work.read(Path::new(TO))?, target);
        let mut files = vec![
            SavedFile::new(&work.path().join(FROM), STUB.as_bytes().to_vec()),
            SavedFile::new(&work.path().join(TO), target),
        ];
        files.sort_by(|left, right| left.path.cmp(&right.path));
        assert_eq!(store.take(Moment::Now), Some((files, false)));
        assert!(RootMove::read(&work)?.is_none());
        Ok(())
    }

    #[test]
    fn a_journal_that_cannot_be_read_is_cleared_and_nothing_else_is_touched()
    -> Result<(), WriteError> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let (old_dir, old_name) = destination(&work, Path::new(FROM), true)?;
        create_new(old_dir.as_fd(), old_name, ORIGINAL.as_bytes())?;
        let (dir, name) = destination(&work, Path::new(JOURNAL), true)?;
        create_new(dir.as_fd(), name, b"{ not a journal")?;

        Store::default().recover_root_move(&work)?;

        assert!(RootMove::read(&work)?.is_none());
        assert_eq!(work.read(Path::new(FROM))?, ORIGINAL.as_bytes());
        Ok(())
    }

    fn exchange(work: &Directory, pending: &RootMove) -> Result<(), WriteError> {
        let (old_dir, old_name) = destination(work, Path::new(FROM), false)?;
        let (new_dir, new_name) = destination(work, Path::new(TO), false)?;
        pending.exchange((old_dir.as_fd(), old_name), (new_dir.as_fd(), new_name))
    }
}
