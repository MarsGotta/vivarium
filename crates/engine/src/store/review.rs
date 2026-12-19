//! Versioned review metadata, using the store's checked writes for existing and new files.

use std::{
    fs::File,
    io,
    os::fd::AsFd,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

use rustix::fs::{AtFlags, unlinkat};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::{
    Directory, SavedFile, Store, WriteError, create_new, discard_written, hash, write_stamped,
};

pub(super) const SPACE_SETTINGS: &str = ".vivarium/space.json";

/// Serializes a branch write and its review records with other instances of Vivarium.
pub(crate) fn lock(work: &Path) -> io::Result<File> {
    lock_at(&Directory::open(work)?)
}

pub(crate) fn lock_at(work: &Directory) -> io::Result<File> {
    let directory = work.reopen()?;
    super::decisions::lock_file(&directory)?;
    Ok(directory)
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
        self.bytes
            .as_deref()
            .map(serde_json::from_slice)
            .transpose()
            .map_err(io::Error::other)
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

pub(crate) fn sidecar(work: &Directory, branch: &Path, folder: &str) -> io::Result<Sidecar> {
    let relative = branch.strip_prefix(work.path()).map_err(io::Error::other)?;
    let mut name = relative.as_os_str().to_os_string();
    name.push(".json");
    read_sidecar(work, Path::new(".vivarium").join(folder).join(name))
}

pub(crate) fn space_settings(root: &Path) -> io::Result<(File, Sidecar)> {
    let dir = Directory::open(root)?;
    let lock = lock_at(&dir)?;
    let path = PathBuf::from(SPACE_SETTINGS);
    let mut file = read_sidecar(&dir, path.clone())?;
    if !file.exists() {
        super::restore_space_settings(&dir);
        file = read_sidecar(&dir, path)?;
    }
    Ok((lock, file))
}

/// A file of the space's own `.vivarium/` folder, read as a record the engine keeps and saves through the store.
pub(crate) fn space_file(space: &Directory, relative: &str) -> io::Result<Sidecar> {
    read_sidecar(space, PathBuf::from(relative))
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

pub(crate) fn leaves(work: &Directory, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, "leaves")
}

pub(crate) fn tracking(work: &Directory, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, "comment-anchors")
}

pub(crate) fn pending(work: &Directory, branch: &Path) -> io::Result<Sidecar> {
    sidecar(work, branch, "comment-decisions")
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
