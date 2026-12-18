use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, RenameFlags, renameat_with, unlinkat};
use serde::{Deserialize, Serialize};
use vivarium_core::split;

use super::{
    Directory, SavedFile, Store, WriteError, create_new, destination, directory, discard_written,
    hash, refused, still_holds, write_stamped,
};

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
}

impl Store {
    /// Exchanges the original root with a redirect, then applies the metadata at its new path.
    pub(crate) fn relocate_root(
        &mut self,
        work: &Directory,
        (from, to): (&Path, &Path),
        base: &str,
        moved: String,
        stub: String,
    ) -> Result<(), WriteError> {
        let pending = RootMove {
            from: from.to_owned(),
            to: to.to_owned(),
            base: base.to_owned(),
            front: split(&moved).front.to_owned(),
            body: Some(split(&moved).body.to_owned()),
            target: hash(moved.as_bytes()),
            stub,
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
            let _ = self.recover_root_move(work);
            return Err(error);
        }
        let saved = pending.finish(new)?;
        self.remember_write(
            SavedFile::new(&work.path().join(from), pending.stub.into_bytes()),
            from_proof,
        );
        self.remember_write(SavedFile::new(&work.path().join(to), saved), to_proof);
        clear_journal(work)?;
        Ok(())
    }

    /// The redirect at the source distinguishes a completed exchange from a reservation.
    pub(crate) fn recover_root_move(&mut self, work: &Directory) -> Result<(), WriteError> {
        let Some(pending) = RootMove::read(work)? else {
            return Ok(());
        };
        if let Some(saved) = pending.recover(work)? {
            self.remember(SavedFile::new(
                &work.path().join(&pending.from),
                pending.stub.into_bytes(),
            ));
            self.remember(SavedFile::new(&work.path().join(&pending.to), saved));
        }
        clear_journal(work)?;
        Ok(())
    }
}

impl RootMove {
    fn read(work: &Directory) -> io::Result<Option<Self>> {
        match work.read(Path::new(JOURNAL)) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(io::Error::other),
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

    fn exchange(work: &Directory, pending: &RootMove) -> Result<(), WriteError> {
        let (old_dir, old_name) = destination(work, Path::new(FROM), false)?;
        let (new_dir, new_name) = destination(work, Path::new(TO), false)?;
        pending.exchange((old_dir.as_fd(), old_name), (new_dir.as_fd(), new_name))
    }
}
