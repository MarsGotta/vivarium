//! Checked multi-file changes to branch order. The journal keeps every original
//! recoverable until every replacement has been installed.

use std::fs::{File, Permissions};
use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, unlinkat};
use serde::{Deserialize, Serialize};

use super::{
    Directory, SavedFile, Store, WriteError, aside_name, can_exchange, create_new, directory,
    failed, fill, hash, move_if_absent, still_holds,
};

const PENDING: &str = ".reorder-pending.json";
const COMPLETE: &str = ".reorder-complete.json";

pub(crate) struct Change {
    pub(crate) path: PathBuf,
    pub(crate) before: Option<Vec<u8>>,
    pub(crate) after: Option<Vec<u8>>,
    /// Permissions to carry from a file being relocated.
    pub(crate) permissions: Option<Permissions>,
}

#[derive(Serialize, Deserialize)]
struct Files {
    path: PathBuf,
    temp: Option<PathBuf>,
    backup: Option<PathBuf>,
    original: Option<String>,
    replacement: Option<Fingerprint>,
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
struct Fingerprint {
    device: u64,
    inode: u64,
    hash: String,
}

struct Staged {
    folder: File,
    files: Files,
}

impl Store {
    /// Holds the bytes of files about to be deleted so the next version records them, whether or not
    /// the history had them yet: what is deleted always has a copy there.
    pub(crate) fn keep_copies(&mut self, work: &Directory, files: &[(PathBuf, Vec<u8>)]) {
        for (path, bytes) in files {
            self.remember(SavedFile::new(&work.path().join(path), bytes.clone()));
        }
    }

    pub(crate) fn reorder(
        &mut self,
        work: &Directory,
        changes: &[Change],
    ) -> Result<(), WriteError> {
        if changes.is_empty() {
            return Ok(());
        }
        if !work.is_current() {
            return Err(WriteError::Changed);
        }
        recover(work)?;
        let proofs: Vec<_> = changes
            .iter()
            .map(|change| self.review_write(&work.path().join(&change.path)))
            .collect();
        transact(work, changes)?;
        for (change, proof) in changes.iter().zip(proofs) {
            let path = work.path().join(&change.path);
            if let Some(bytes) = &change.after {
                self.remember_write(SavedFile::new(&path, bytes.clone()), proof);
            } else {
                if let Some(proof) = proof {
                    proof.record(None);
                }
                self.remember(SavedFile::removed(&path));
            }
        }
        Ok(())
    }
}

fn transact(work: &Directory, changes: &[Change]) -> Result<(), WriteError> {
    let files = changes
        .iter()
        .map(|change| Staged::new(work, change))
        .collect::<Result<Vec<_>, _>>()?;
    let meta = work.parent_of(Path::new(".vivarium").join(PENDING).as_path(), true)?;
    let dir = meta.as_fd();
    let pending = Path::new(PENDING);
    let complete = Path::new(COMPLETE);
    let description: Vec<_> = files.iter().map(|file| &file.files).collect();
    let bytes = serde_json::to_vec(&description).map_err(io::Error::other)?;
    create_new(dir, pending, &bytes)?;
    let result = install_all(&files, changes, &meta)
        .and_then(|()| move_if_absent(dir, pending, complete).map_err(failed));
    if result.is_err() {
        // If recovery itself fails, the pending journal is available when the work is reopened.
        let _ = recover_journal(work, &meta, pending, false);
        return result;
    }
    let _ = meta.sync_all();
    let _ = recover_journal(work, &meta, complete, true);
    Ok(())
}

fn install_all(files: &[Staged], changes: &[Change], journal: &File) -> Result<(), WriteError> {
    journal.sync_all()?;
    for (file, change) in files.iter().zip(changes) {
        file.hold(change.before.as_deref())?;
    }
    for file in files {
        if let Some(temp) = &file.files.temp {
            move_if_absent(file.folder.as_fd(), temp, file.files.name()?).map_err(failed)?;
        }
        file.folder.sync_all()?;
    }
    Ok(())
}

impl Staged {
    fn new(work: &Directory, change: &Change) -> Result<Self, WriteError> {
        let folder = work.parent_of(&change.path, change.before.is_none())?;
        let name = Path::new(change.path.file_name().ok_or_else(invalid_journal)?);
        if let Some(before) = &change.before {
            can_exchange(folder.as_fd(), name)?;
            still_holds(folder.as_fd(), name, &hash(before))?;
        }
        let backup = change.before.as_ref().map(|_| aside_name(name));
        let mut staged = Self {
            folder,
            files: Files {
                path: change.path.clone(),
                temp: None,
                backup,
                original: change.before.as_ref().map(|bytes| hash(bytes)),
                replacement: None,
            },
        };
        if let Some(bytes) = &change.after {
            staged.prepare(name, bytes, change)?;
        }
        Ok(staged)
    }

    fn prepare(&mut self, name: &Path, bytes: &[u8], change: &Change) -> Result<(), WriteError> {
        let dir = self.folder.as_fd();
        let temp = fill(dir, name, bytes, change.before.is_some())?;
        self.files.temp = Some(temp.clone());
        let file = directory::open_file(dir, &temp)?;
        self.files.replacement = Some(Fingerprint::new(&file, hash(bytes))?);
        if let Some(permissions) = &change.permissions {
            file.set_permissions(permissions.clone())?;
            file.sync_all()?;
        }
        Ok(())
    }

    fn hold(&self, before: Option<&[u8]>) -> Result<(), WriteError> {
        let (Some(backup), Some(before)) = (&self.files.backup, before) else {
            return Ok(());
        };
        let dir = self.folder.as_fd();
        move_if_absent(dir, self.files.name()?, backup).map_err(failed)?;
        if directory::read_file(dir, backup)? != before {
            return Err(WriteError::Changed);
        }
        Ok(())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if let Some(temp) = &self.files.temp {
            let _ = remove_if_ours(self.folder.as_fd(), temp, self.files.replacement.as_ref());
        }
    }
}

impl Fingerprint {
    fn new(file: &File, hash: String) -> io::Result<Self> {
        let metadata = file.metadata()?;
        Ok(Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            hash,
        })
    }

    fn matches(&self, dir: BorrowedFd<'_>, name: &Path) -> bool {
        directory::open_file(dir, name)
            .and_then(|file| {
                let before = Self::new(&file, String::new())?;
                if self.device != before.device || self.inode != before.inode {
                    return Ok(false);
                }
                use std::io::Read;
                let mut bytes = Vec::new();
                (&file).read_to_end(&mut bytes)?;
                Ok(hash(&bytes) == self.hash)
            })
            .unwrap_or(false)
    }
}

pub(crate) fn recover(work: &Directory) -> io::Result<()> {
    let meta = match work.parent_of(Path::new(".vivarium").join(PENDING).as_path(), false) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    recover_journal(work, &meta, Path::new(COMPLETE), true)?;
    recover_journal(work, &meta, Path::new(PENDING), false)
}

fn recover_journal(
    work: &Directory,
    meta: &File,
    journal: &Path,
    complete: bool,
) -> io::Result<()> {
    let bytes = match directory::read_file(meta.as_fd(), journal) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let files: Vec<Files> = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
    for item in files.iter().rev() {
        item.recover(work, complete)?;
    }
    unlinkat(meta, journal, AtFlags::empty())?;
    meta.sync_all()
}

impl Files {
    fn name(&self) -> io::Result<&Path> {
        self.path
            .file_name()
            .map(Path::new)
            .ok_or_else(invalid_journal)
    }

    fn recover(&self, work: &Directory, complete: bool) -> io::Result<()> {
        self.validate()?;
        let folder = work.parent_of(&self.path, false)?;
        let dir = folder.as_fd();
        if !complete {
            self.restore(dir)?;
        } else if let (Some(backup), Some(base)) = (&self.backup, &self.original)
            && still_holds(dir, backup, base).is_ok()
        {
            remove(dir, backup)?;
        }
        if let Some(temp) = &self.temp {
            remove_if_ours(dir, temp, self.replacement.as_ref())?;
        }
        folder.sync_all()
    }

    fn restore(&self, dir: BorrowedFd<'_>) -> io::Result<()> {
        let name = self.name()?;
        if let Some(temp) = &self.temp {
            // Moving it aside first ensures another process's replacement is never unlinked.
            reclaim(dir, name, temp, self.replacement.as_ref())?;
        }
        if let Some(backup) = &self.backup {
            absent_or_gone(move_if_absent(dir, backup, name))?;
        }
        Ok(())
    }

    fn validate(&self) -> io::Result<()> {
        let name = self.name()?.to_str().ok_or_else(invalid_journal)?;
        let backup = self
            .backup
            .as_deref()
            .map(|path| scratch(path, name, super::ASIDE_MARKER));
        let temp = self
            .temp
            .as_deref()
            .map(|path| scratch(path, name, ".vivarium-tmp-"));
        if backup == Some(false) || temp == Some(false) || !managed_path(&self.path) {
            return Err(invalid_journal());
        }
        Ok(())
    }
}

fn managed_path(path: &Path) -> bool {
    if path == Path::new(".vivarium").join(super::review::MENTION_DISMISSALS)
        || path == Path::new(crate::tree::LOCATIONS)
    {
        return true;
    }
    if let Some(path) = path.to_str()
        && crate::tree::valid_id(path)
    {
        return true;
    }
    if is_work_file(path) || is_notebook_entry(path) || is_picture_of_managed(path) {
        return true;
    }
    if is_conversation(path) {
        return true;
    }
    ["leaves", "comment-anchors", "comment-decisions"]
        .iter()
        .any(|folder| {
            path.strip_prefix(Path::new(".vivarium").join(folder))
                .ok()
                .and_then(Path::to_str)
                .and_then(|id| id.strip_suffix(".json"))
                .is_some_and(crate::tree::valid_id)
        })
}

/// Whether a path is a conversation of the chat, which the author may delete and take back.
fn is_conversation(path: &Path) -> bool {
    path.strip_prefix(Path::new(".vivarium/conversations"))
        .ok()
        .and_then(Path::to_str)
        .and_then(|name| name.strip_suffix(".json"))
        .is_some_and(|id| {
            id.len() == 36
                && id
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
        })
}

/// Whether a path is an entry of the Cuaderno: a Markdown file in a folder under `notebook/`, nothing hidden.
fn is_notebook_entry(path: &Path) -> bool {
    path.starts_with("notebook")
        && path.extension().is_some_and(|extension| extension == "md")
        && path.components().all(|part| {
            matches!(part, std::path::Component::Normal(name) if !name.to_string_lossy().starts_with('.'))
        })
}

/// The work's `index.md`, a root, or one of the work's own documents: the Escaleta is rewritten with the branches it names.
fn is_work_file(path: &Path) -> bool {
    path == Path::new("index.md")
        || crate::roots::is_root_file(path)
        || path
            .to_str()
            .is_some_and(|id| crate::tree::document_kind(id).is_some())
}

/// Whether a path is a picture in the folder a managed file keeps its pictures in (`<stem>.assets/`), however deep: they go where the file goes.
fn is_picture_of_managed(path: &Path) -> bool {
    let parts: Vec<&str> = path
        .components()
        .filter_map(|part| part.as_os_str().to_str())
        .collect();
    if parts.len() != path.components().count()
        || parts
            .iter()
            .any(|part| part.is_empty() || part.starts_with('.'))
    {
        return false;
    }
    let Some(at) = parts.iter().position(|part| part.ends_with(".assets")) else {
        return false;
    };
    if at + 1 >= parts.len() {
        return false;
    }
    let stem = parts[at].trim_end_matches(".assets");
    let owner: PathBuf = parts[..at]
        .iter()
        .collect::<PathBuf>()
        .join(format!("{stem}.md"));
    !stem.is_empty()
        && !matches!(owner.to_str(), Some(id) if id.contains(".."))
        && managed_path(&owner)
}

fn scratch(path: &Path, name: &str, marker: &str) -> bool {
    path.parent() == Some(Path::new(""))
        && path.to_str().is_some_and(|path| {
            path.strip_prefix(&format!(".{name}{marker}"))
                .is_some_and(|suffix| {
                    let Some((pid, count)) = suffix.split_once('-') else {
                        return false;
                    };
                    pid.parse::<u32>().is_ok() && count.parse::<u32>().is_ok()
                })
        })
}

fn reclaim(
    dir: BorrowedFd<'_>,
    name: &Path,
    temp: &Path,
    replacement: Option<&Fingerprint>,
) -> io::Result<()> {
    let Some(replacement) = replacement.filter(|entry| entry.matches(dir, name)) else {
        return Ok(());
    };
    match move_if_absent(dir, name, temp) {
        Ok(()) if !replacement.matches(dir, temp) => {
            absent_or_gone(move_if_absent(dir, temp, name))
        }
        result => absent_or_gone(result),
    }
}

fn remove_if_ours(
    dir: BorrowedFd<'_>,
    name: &Path,
    replacement: Option<&Fingerprint>,
) -> io::Result<()> {
    if replacement.is_some_and(|entry| entry.matches(dir, name)) {
        remove(dir, name)?;
    }
    Ok(())
}

fn remove(dir: BorrowedFd<'_>, name: &Path) -> io::Result<()> {
    match unlinkat(dir, name, AtFlags::empty()) {
        Err(rustix::io::Errno::NOENT) => Ok(()),
        other => other.map_err(Into::into),
    }
}

fn absent_or_gone(result: Result<(), rustix::io::Errno>) -> io::Result<()> {
    match result {
        Err(rustix::io::Errno::NOENT | rustix::io::Errno::EXIST) => Ok(()),
        other => other.map_err(Into::into),
    }
}

fn invalid_journal() -> io::Error {
    io::Error::other("invalid branch move journal")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn opening_after_an_interrupted_move_restores_every_original() -> Result<(), WriteError> {
        let work = tempfile::tempdir()?;
        let source = PathBuf::from("branches/a.md");
        let target = PathBuf::from("branches/b.md");
        fs::create_dir(work.path().join("branches"))?;
        fs::write(work.path().join(&source), b"Original")?;
        let work = Directory::open(work.path())?;
        let changes = [
            Change {
                path: source.clone(),
                before: Some(b"Original".to_vec()),
                after: None,
                permissions: None,
            },
            Change {
                path: target.clone(),
                before: None,
                after: Some(b"Replacement".to_vec()),
                permissions: None,
            },
        ];
        interrupt_after_install(&work, &changes)?;
        assert_eq!(work.read(&target)?, b"Replacement");
        recover(&work)?;
        assert_eq!(work.read(&source)?, b"Original");
        assert_eq!(
            work.read(&target).err().map(|err| err.kind()),
            Some(io::ErrorKind::NotFound)
        );
        Ok(())
    }
    fn interrupt_after_install(work: &Directory, changes: &[Change]) -> Result<(), WriteError> {
        let files = changes
            .iter()
            .map(|change| Staged::new(work, change))
            .collect::<Result<Vec<_>, _>>()?;
        let meta = work.parent_of(Path::new(".vivarium").join(PENDING).as_path(), true)?;
        let entries: Vec<_> = files.iter().map(|file| &file.files).collect();
        let data = serde_json::to_vec(&entries).map_err(io::Error::other)?;
        create_new(meta.as_fd(), Path::new(PENDING), &data)?;
        install_all(&files, changes, &meta)
    }

    #[test]
    fn only_pictures_in_the_folder_of_a_managed_file_are_managed() {
        for yes in [
            "branches/ep1/part-2.assets/c.png",
            "branches/ep1/ch-1/branch.assets/more/d.png",
            "roots/characters/nora.assets/p.jpg",
        ] {
            assert!(managed_path(Path::new(yes)), "{yes}");
        }
        for no in [
            "notes/x.assets/c.png",
            "branches/ep1/part-2.assets",
            "branches/.hidden/part-2.assets/c.png",
            ".vivarium/branches/x.assets/c.png",
            "branches/../x.assets/c.png",
            "branches/ep1/.assets/c.png",
        ] {
            assert!(!managed_path(Path::new(no)), "{no}");
        }
    }
}
