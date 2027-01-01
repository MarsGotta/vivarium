//! Versioned review metadata, using the store's checked writes for existing and new files.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, unlinkat};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use vivarium_core::normalize_name;

use super::branch_records::BranchRecord;
use super::{
    Directory, SavedFile, Store, WriteError, create_new, discard_written, hash, write_stamped,
};

pub(crate) const SPACE_SETTINGS: &str = ".vivarium/space.json";

/// The files of a folder, held: no other instance of Vivarium and no other thread writes in it meanwhile. It is taken after the
/// engine's state, never before it, and one thread never takes the same folder twice: both would wait for ever.
#[must_use]
pub(crate) struct Files {
    _folder: File,
    _counted: order::Counted,
}

/// Serializes a branch write and its review records with other instances of Vivarium.
pub(crate) fn lock(work: &Path) -> io::Result<Files> {
    lock_at(&Directory::open(work)?)
}

pub(crate) fn lock_at(work: &Directory) -> io::Result<Files> {
    let directory = work.reopen()?;
    super::decisions::lock_file(&directory)?;
    Ok(Files {
        _folder: directory,
        _counted: order::Counted::new(),
    })
}

/// How many folders this thread holds.
mod order {
    use std::cell::Cell;
    use std::marker::PhantomData;

    thread_local! {
        static HELD: Cell<usize> = const { Cell::new(0) };
    }

    /// It stays in the thread that made it.
    pub(super) struct Counted(PhantomData<*const ()>);

    impl Counted {
        pub(super) fn new() -> Counted {
            HELD.set(HELD.get() + 1);
            Counted(PhantomData)
        }
    }

    impl Drop for Counted {
        fn drop(&mut self) {
            // The thread may be ending, with its counter gone already.
            let _ = HELD.try_with(|held| held.set(held.get() - 1));
        }
    }

    pub(super) fn held() -> usize {
        HELD.get()
    }
}

/// Fails, in a test, when this thread holds the files of a folder: the engine's state is taken before them.
pub(crate) fn assert_none_held() {
    #[cfg(debug_assertions)]
    assert!(
        order::held() == 0,
        "the engine's state is taken before the files of a work, never after them"
    );
}

/// The same for the works these paths of the space are in. A file of the space itself, or of a work that is not there yet, has no work
/// to hold.
pub(crate) fn lock_works(space: &Directory, paths: &[&str]) -> io::Result<Vec<Files>> {
    let works: BTreeMap<String, &str> = paths
        .iter()
        .filter_map(|path| path.split('/').next())
        .map(|work| (normalize_name(work), work))
        .collect();
    works
        .into_values()
        .filter_map(|work| Directory::open(&space.path().join(work)).ok())
        .map(|work| lock_at(&work))
        .collect()
}

pub(crate) struct Sidecar {
    work: Directory,
    relative: PathBuf,
    bytes: Option<Vec<u8>>,
}

impl Sidecar {
    pub(crate) fn relative(&self) -> &Path {
        &self.relative
    }

    pub(crate) fn exists(&self) -> bool {
        self.bytes.is_some()
    }

    /// What the file held when it was read, for a change that is written over those bytes and no others.
    pub(crate) fn into_bytes(self) -> Option<Vec<u8>> {
        self.bytes
    }

    pub(super) fn holds_json(&self, bytes: &[u8]) -> bool {
        self.bytes.as_deref() == Some(bytes)
            || serde_json::from_slice::<Value>(bytes).is_ok_and(|saved| {
                self.decode::<Value>()
                    .is_ok_and(|current| current == Some(saved))
            })
    }

    pub(crate) fn clear(&mut self, store: &Store) -> io::Result<()> {
        if self.bytes.is_some() {
            let (parent, name) = self.destination(false)?;
            let proof = store.review_write(&self.work.path().join(&self.relative));
            unlinkat(&parent, name, AtFlags::empty())?;
            if let Some(proof) = proof {
                proof.record(None);
            }
            self.bytes = None;
        }
        Ok(())
    }

    pub(crate) fn decode<T: DeserializeOwned>(&self) -> io::Result<Option<T>> {
        // The error names the file and nothing else: what the parser says may quote the author.
        let unreadable = |_| {
            let said = format!("{} cannot be read", self.relative.display());
            io::Error::new(io::ErrorKind::InvalidData, said)
        };
        self.bytes
            .as_deref()
            .map(serde_json::from_slice)
            .transpose()
            .map_err(unreadable)
    }

    pub(crate) fn save(
        &mut self,
        store: &mut Store,
        data: &impl Serialize,
    ) -> Result<(), WriteError> {
        let mut bytes = serde_json::to_vec(data).map_err(io::Error::other)?;
        bytes.push(b'\n');
        if self.bytes.as_ref() == Some(&bytes) {
            return Ok(());
        }
        let path = self.work.path().join(&self.relative);
        let proof = store.review_write(&path);
        let (parent, name) = self.destination(self.bytes.is_none())?;
        match &self.bytes {
            Some(old) => {
                write_stamped(parent.as_fd(), name, &bytes, &hash(old))?;
            }
            None => create_new(parent.as_fd(), name, &bytes)?,
        }
        if !self.in_place(&parent) {
            // The folder went elsewhere (into another work) while the bytes were written into it:
            // they are taken back there, and nothing is saved here.
            self.undo(&parent, name, &bytes);
            return Err(WriteError::Changed);
        }
        store.remember_write(SavedFile::new(&path, bytes.clone()), proof);
        self.bytes = Some(bytes);
        Ok(())
    }

    /// Whether the folder the record was written in is still the one its path names in this work.
    fn in_place(&self, parent: &File) -> bool {
        let named = self.work.parent_of(&self.relative, false);
        self.work.is_current()
            && named
                .and_then(|named| Ok((named.metadata()?, parent.metadata()?)))
                .is_ok_and(|(named, held)| (named.dev(), named.ino()) == (held.dev(), held.ino()))
    }

    /// Puts back what the record held in a folder that left the work while it was written, only over
    /// the bytes this save wrote.
    fn undo(&self, parent: &File, name: &Path, written: &[u8]) {
        let _ = match &self.bytes {
            Some(old) => write_stamped(parent.as_fd(), name, old, &hash(written)).map(|_| ()),
            None => discard_written(parent.as_fd(), name, &hash(written)),
        };
    }

    fn destination(&self, create: bool) -> io::Result<(File, &Path)> {
        if !self.work.is_current() {
            return Err(io::Error::other("the work's directory changed"));
        }
        let name = self
            .relative
            .file_name()
            .ok_or_else(|| io::Error::other("no sidecar name"))?;
        Ok((
            self.work.parent_of(&self.relative, create)?,
            Path::new(name),
        ))
    }
}

/// One record of the branch whose file is at `branch`.
pub(crate) fn sidecar(
    work: &Directory,
    branch: &Path,
    record: BranchRecord,
) -> io::Result<Sidecar> {
    let relative = branch.strip_prefix(work.path()).map_err(io::Error::other)?;
    let mut name = record.directory().join(relative).into_os_string();
    name.push(".json");
    read_sidecar(work, name.into())
}

pub(crate) fn space_settings(root: &Path) -> io::Result<(Files, Sidecar)> {
    let dir = Directory::open(root)?;
    let lock = lock_at(&dir)?;
    let file = read_sidecar(&dir, PathBuf::from(SPACE_SETTINGS))?;
    Ok((lock, file))
}

/// A file of the space's own `.vivarium/` folder, read as a record the engine keeps and saves through the store.
pub(crate) fn space_file(space: &Directory, relative: &str) -> io::Result<Sidecar> {
    read_whole(space, PathBuf::from(relative))
}

/// `read_sidecar` for who may hold nothing. A save has the file out of its place for a moment, so one that is not there is looked for
/// again with the folder's lock, under which no save is half way. Who holds a folder already takes no other one here: asking for the
/// same one again would wait for ever.
pub(crate) fn read_whole(folder: &Directory, relative: PathBuf) -> io::Result<Sidecar> {
    read_among(folder, relative, &[folder])
}

/// [`read_whole`] for a record whose writers may hold the lock of another folder: the locks of all of them, taken in the order
/// given.
pub(crate) fn read_among(
    folder: &Directory,
    relative: PathBuf,
    writers: &[&Directory],
) -> io::Result<Sidecar> {
    let file = read_sidecar(folder, relative.clone())?;
    if file.exists() || order::held() > 0 {
        return Ok(file);
    }
    let _files = lock_each(writers)?;
    read_sidecar(folder, relative)
}

/// [`Directory::open_regular`] for who may hold nothing, as [`read_whole`] reads: a file that is not there is looked for again
/// with the locks of its `writers`, taken in the order given.
pub(crate) fn open_whole(
    folder: &Directory,
    relative: &Path,
    writers: &[&Directory],
) -> io::Result<File> {
    match folder.open_regular(relative) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && order::held() == 0 => {
            let _files = lock_each(writers)?;
            folder.open_regular(relative)
        }
        found => found,
    }
}

/// [`Directory::entries`] for who may hold nothing. A listing cannot know that a file being saved is missing from it, so it is
/// made with the locks of the folder's `writers`, as [`open_whole`] reads again.
pub(crate) fn list_whole(
    folder: &Directory,
    relative: &Path,
    writers: &[&Directory],
) -> io::Result<Vec<(OsString, bool)>> {
    let _files = if order::held() == 0 {
        lock_each(writers)?
    } else {
        Vec::new()
    };
    folder.entries(relative)
}

fn lock_each(folders: &[&Directory]) -> io::Result<Vec<Files>> {
    folders.iter().map(|folder| lock_at(folder)).collect()
}

pub(crate) const MENTION_DISMISSALS: &str = "mention-dismissals.json";

pub(crate) fn mention_dismissals(work: &Directory) -> io::Result<Sidecar> {
    read_sidecar(work, Path::new(".vivarium").join(MENTION_DISMISSALS))
}

pub(crate) fn read_sidecar(work: &Directory, relative: PathBuf) -> io::Result<Sidecar> {
    let bytes = match work.read(&relative) {
        Ok(source) => Some(source),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    Ok(Sidecar {
        work: work.clone(),
        relative,
        bytes,
    })
}

/// A record the engine keeps as JSON, with the hash a writer gives back as its base: the empty one, with no base, when there is no
/// file. One that cannot be read is an error that names it, so that nobody writes an empty one over it.
pub(crate) fn read_record<T: DeserializeOwned + Default>(
    folder: &Directory,
    relative: &str,
) -> io::Result<(T, Option<String>)> {
    let file = read_whole(folder, PathBuf::from(relative))?;
    let base = file.bytes.as_deref().map(hash);
    Ok((file.decode()?.unwrap_or_default(), base))
}

pub(crate) fn leaves(work: &Directory, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, BranchRecord::Comments)
}

pub(crate) fn tracking(work: &Directory, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, BranchRecord::Anchors)
}

pub(crate) fn pending(work: &Directory, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, BranchRecord::CommentDecisions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn tools_4_a_parent_replaced_after_read_cannot_redirect_a_sidecar_save()
    -> Result<(), Box<dyn std::error::Error>> {
        let work = tempfile::tempdir()?;
        let outside = tempfile::tempdir()?;
        let work = Directory::open(work.path())?;
        let branch = work.path().join("branches/part-2.md");
        let parent = work.path().join(".vivarium/leaves/branches");
        let name = "part-2.md.json";
        prepare_sidecars(&parent, outside.path(), name)?;
        let mut existing = leaves(&work, &branch)?;
        let mut missing = leaves(&work, &work.path().join("branches/part-3.md"))?;
        let moved = redirect_parent(&parent, outside.path())?;
        let mut store = Store::default();
        for file in [&mut existing, &mut missing] {
            assert!(file.save(&mut store, &vec![1]).is_err());
        }
        check_sidecars(outside.path(), &moved, name)?;
        Ok(())
    }

    /// tools-edges: a folder of comments moved into a sibling work while a record is written in it
    /// keeps what it held there, and the save is refused.
    #[test]
    fn a_folder_of_comments_moved_into_another_work_mid_save_keeps_its_bytes()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let ours = space.path().join("ours");
        let theirs = space.path().join("theirs/.vivarium");
        fs::create_dir_all(&theirs)?;
        let folder = ours.join(".vivarium/leaves");
        fs::create_dir_all(folder.join("branches"))?;
        fs::write(folder.join("branches/part-2.md.json"), b"[]\n")?;
        let work = Directory::open(&ours)?;
        let mut leaves = leaves(&work, &ours.join("branches/part-2.md"))?;
        let (from, to) = (folder.clone(), theirs.join("leaves"));
        super::super::on_aside_read(Some(Box::new(move |_: &Path| {
            let _ = fs::rename(&from, &to);
        })));

        let saved = leaves.save(&mut Store::default(), &vec![1]);

        super::super::on_aside_read(None);
        assert!(saved.is_err(), "the save says it was made");
        assert_eq!(
            fs::read(theirs.join("leaves/branches/part-2.md.json"))?,
            b"[]\n"
        );
        Ok(())
    }

    fn check_sidecars(outside: &Path, moved: &Path, name: &str) -> io::Result<()> {
        assert_eq!(fs::read(outside.join(name))?, b"[]\n");
        assert_eq!(fs::read_dir(outside)?.count(), 1);
        assert_eq!(fs::read(moved.join(name))?, b"[]\n");
        Ok(())
    }

    fn prepare_sidecars(parent: &Path, outside: &Path, name: &str) -> io::Result<()> {
        fs::create_dir_all(parent)?;
        fs::write(parent.join(name), b"[]\n")?;
        fs::write(outside.join(name), b"[]\n")
    }

    fn redirect_parent(parent: &Path, outside: &Path) -> io::Result<PathBuf> {
        let moved = parent.with_file_name("former-branches");
        fs::rename(parent, &moved)?;
        symlink(outside, parent)?;
        Ok(moved)
    }
}
