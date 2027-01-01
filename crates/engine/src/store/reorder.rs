//! Checked multi-file changes to branch order. The journal keeps every original
//! recoverable until every replacement has been installed.

use std::fs::{File, Permissions};
use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, renameat, unlinkat};
use serde::{Deserialize, Serialize};

use super::{
    Directory, SavedFile, Store, WriteError, aside_name, can_exchange, create_new, directory,
    failed, fill, hash, move_if_absent, still_holds,
};
use crate::base::trouble_log::Heeded;
use crate::store::branch_records::{self, BranchRecord};
use crate::store::layout::{self, LOCATIONS, WORK_TYPES};

const PENDING: &str = ".reorder-pending.json";
const COMPLETE: &str = ".reorder-complete.json";
/// A journal that says nothing the recovery understands: kept for whoever looks into it, and never read again.
const UNREAD: &str = ".reorder-unread.json";

#[derive(Debug, Clone)]
pub(crate) struct Change {
    pub(crate) path: PathBuf,
    pub(crate) before: Option<Vec<u8>>,
    pub(crate) after: Option<Vec<u8>>,
    /// Permissions to carry from a file being relocated.
    pub(crate) permissions: Option<Permissions>,
}

impl Change {
    /// The change that puts the file back.
    pub(crate) fn reversed(&self) -> Self {
        Self {
            path: self.path.clone(),
            before: self.after.clone(),
            after: self.before.clone(),
            permissions: self.permissions.clone(),
        }
    }
}

/// Adds what a step of a change wrote to what the steps before it did: a file written again keeps what it held before
/// the first time, unless somebody wrote in it in between, and then taking it back finds it changed.
pub(crate) fn follow_on(done: &mut Vec<Change>, changes: &[Change]) {
    for change in changes {
        match done.iter_mut().find(|one| one.path == change.path) {
            Some(known) if known.after == change.before => known.after.clone_from(&change.after),
            Some(_) => {}
            None => done.push(change.clone()),
        }
    }
    done.retain(|one| one.before != one.after);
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
    /// Holds the bytes of files about to be deleted or written over so the next version records them, whether or not
    /// the history had them yet: what goes always has a copy there.
    pub(crate) fn keep_copies(&mut self, work: &Directory, files: &[(PathBuf, Vec<u8>)]) {
        for (path, bytes) in files {
            self.wait_for_version(SavedFile::new(&work.path().join(path), bytes.clone()));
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
    // A path the recovery would not know is refused while nothing is written: its copies would be left behind for ever.
    if changes.iter().any(|change| !managed_path(&change.path)) {
        return Err(WriteError::Io(invalid_journal()));
    }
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
        recover_journal(work, &meta, pending, false).noted("work", "reorder-recovery");
        return result;
    }
    let _ = meta.sync_all();
    recover_journal(work, &meta, complete, true).noted("work", "reorder-recovery");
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
    let Ok(files) = serde_json::from_slice::<Vec<Files>>(&bytes) else {
        renameat(meta, journal, meta, UNREAD)?;
        return meta.sync_all();
    };
    let mut tidied = Ok(());
    // What an entry names and this version does not know is left where it is: it stops neither the rest nor the work.
    for item in files.iter().rev().filter(|item| item.validate().is_ok()) {
        tidied = tidied.and(gone_is_done(item.recover(work, complete)));
    }
    tidied?;
    unlinkat(meta, journal, AtFlags::empty())?;
    meta.sync_all()
}

/// A folder that is no longer there has nothing left to recover.
fn gone_is_done(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

impl Files {
    fn name(&self) -> io::Result<&Path> {
        self.path
            .file_name()
            .map(Path::new)
            .ok_or_else(invalid_journal)
    }

    fn recover(&self, work: &Directory, complete: bool) -> io::Result<()> {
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

/// Whether the path is one of those a change of several files may write, move or take away.
pub(crate) fn managed_path(path: &Path) -> bool {
    if branch_records::naming_branches().any(|record| path == record)
        || path == Path::new(LOCATIONS)
        || path == Path::new(WORK_TYPES)
    {
        return true;
    }
    if let Some(path) = path.to_str()
        && layout::valid_id(path)
    {
        return true;
    }
    if is_work_file(path) || is_kept_note(path) || is_picture_of_managed(path) {
        return true;
    }
    if is_conversation(path) {
        return true;
    }
    BranchRecord::ALL.iter().any(|record| {
        path.strip_prefix(record.directory())
            .ok()
            .and_then(Path::to_str)
            .and_then(|id| id.strip_suffix(".json"))
            .is_some_and(layout::valid_id)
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

/// Whether a path is an entry of the Cuaderno, a note of the archive, a template or a piece of material: a Markdown file under
/// one of their folders, nothing hidden.
fn is_kept_note(path: &Path) -> bool {
    ["notebook", "archive", "templates", "material"]
        .iter()
        .any(|folder| path.starts_with(folder))
        && path.extension().is_some_and(|extension| extension == "md")
        && path.components().all(|part| {
            matches!(part, std::path::Component::Normal(name) if !name.to_string_lossy().starts_with('.'))
        })
}

/// The work's `index.md` or `species.md`, a root, or one of the work's own documents: the Escaleta is rewritten with the branches it names.
fn is_work_file(path: &Path) -> bool {
    path == Path::new("index.md")
        || path == Path::new("species.md")
        || layout::is_root_file(path)
        || path
            .to_str()
            .is_some_and(|id| layout::document_kind(id).is_some())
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

    /// Leaves a finished change whose note could not be tidied, as an app that did not know one of its paths did.
    fn leave_finished(work: &Directory, changes: &[Change]) -> Result<(), WriteError> {
        interrupt_after_install(work, changes)?;
        let meta = work.parent_of(Path::new(".vivarium").join(PENDING).as_path(), false)?;
        move_if_absent(meta.as_fd(), Path::new(PENDING), Path::new(COMPLETE)).map_err(failed)
    }

    fn moved(from: &str, to: &str) -> [Change; 2] {
        [
            Change {
                path: PathBuf::from(from),
                before: Some(b"Original".to_vec()),
                after: None,
                permissions: None,
            },
            Change {
                path: PathBuf::from(to),
                before: None,
                after: Some(b"Replacement".to_vec()),
                permissions: None,
            },
        ]
    }

    fn work_with(files: &[&str]) -> Result<(tempfile::TempDir, Directory), WriteError> {
        let folder = tempfile::tempdir()?;
        for file in files {
            let path = folder.path().join(file);
            fs::create_dir_all(path.parent().ok_or_else(invalid_journal)?)?;
            fs::write(path, b"Original")?;
        }
        let work = Directory::open(folder.path())?;
        Ok((folder, work))
    }

    fn left_beside(folder: &Path) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(folder)? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        names.retain(|name| name.starts_with('.'));
        Ok(names)
    }

    #[test]
    fn a_finished_change_that_brought_a_note_out_of_the_archive_is_tidied() -> Result<(), WriteError>
    {
        let (folder, work) = work_with(&["archive/notes/salt.md"])?;
        leave_finished(
            &work,
            &moved("archive/notes/salt.md", "roots/motifs/salt.md"),
        )?;
        recover(&work)?;
        assert_eq!(
            work.read(Path::new("roots/motifs/salt.md"))?,
            b"Replacement"
        );
        assert_eq!(left_beside(&folder.path().join(".vivarium"))?, [""; 0]);
        assert_eq!(left_beside(&folder.path().join("archive/notes"))?, [""; 0]);
        Ok(())
    }

    #[test]
    fn a_path_the_recovery_does_not_know_keeps_nothing_else_from_being_recovered()
    -> Result<(), WriteError> {
        let (folder, work) = work_with(&["elsewhere/a.md", "branches/b.md"])?;
        let mut changes = Vec::from(moved("elsewhere/a.md", "elsewhere/c.md"));
        changes.extend(moved("branches/b.md", "branches/d.md"));
        interrupt_after_install(&work, &changes)?;
        recover(&work)?;
        assert_eq!(work.read(Path::new("branches/b.md"))?, b"Original");
        assert_eq!(left_beside(&folder.path().join(".vivarium"))?, [""; 0]);
        Ok(())
    }

    #[test]
    fn a_note_that_cannot_be_read_is_kept_aside_and_stops_nothing() -> Result<(), WriteError> {
        let (folder, work) = work_with(&["branches/a.md", ".vivarium/.reorder-pending.json"])?;
        recover(&work)?;
        assert_eq!(left_beside(&folder.path().join(".vivarium"))?, [UNREAD]);
        recover(&work)?;
        transact(&work, &moved("branches/a.md", "branches/b.md"))?;
        assert_eq!(work.read(Path::new("branches/b.md"))?, b"Replacement");
        Ok(())
    }

    #[test]
    fn a_change_the_recovery_would_not_know_is_refused_with_nothing_written()
    -> Result<(), WriteError> {
        let (_folder, work) = work_with(&["elsewhere/a.md"])?;
        assert!(transact(&work, &moved("elsewhere/a.md", "roots/b.md")).is_err());
        assert_eq!(work.read(Path::new("elsewhere/a.md"))?, b"Original");
        assert!(work.read(Path::new("roots/b.md")).is_err());
        Ok(())
    }

    #[test]
    fn templates_the_species_and_material_are_known_to_the_recovery() {
        for yes in [
            "species.md",
            "templates/cancion.md",
            "material/la-marea.md",
            "material/la-marea.assets/p.jpg",
        ] {
            assert!(managed_path(Path::new(yes)), "{yes}");
        }
        for no in [
            "templates/x.json",
            "material/.hidden.md",
            "notes/species.md",
        ] {
            assert!(!managed_path(Path::new(no)), "{no}");
        }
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
