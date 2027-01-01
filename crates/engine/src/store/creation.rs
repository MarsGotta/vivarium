//! Publish newly created directories with an exclusive rename so an existing folder cannot be replaced.

use std::fs;
use std::io;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};

use super::git::Git;
use super::{Directory, SavedFile, Store, move_if_absent};
use crate::store::device;

pub(crate) fn new_space(parent: &Path, name: &str, versions: bool) -> io::Result<PathBuf> {
    let directory = Directory::open(parent)?;
    let staging = staging(parent)?;
    let marker = staging.path().join("vivarium.yml");
    let source = b"vivarium: 1\nkind: author-space\n";
    super::create_new(rustix::fs::CWD, &marker, source)?;
    if versions {
        reject_enclosing_repository(parent)?;
        Git::new(staging.path()).init()?;
        let files = [SavedFile::new(&marker, source.to_vec())];
        if !super::record(staging.path(), &files, true).is_recorded() {
            return Err(io::Error::other(
                "the new space could not start its version history",
            ));
        }
    }
    publish(&directory, staging.path(), Path::new(name))?;
    let _staged = staging.keep();
    Ok(parent.join(name))
}

/// Makes a plain folder an author space, once the author allowed it: the marker at its root and a
/// repository whose first version holds the marker and nothing else. Nothing the author wrote is read,
/// moved or put into the repository.
pub(crate) fn begin_space(root: &Path) -> io::Result<()> {
    initialize_versions(root)?;
    let marker = root.join("vivarium.yml");
    let source = b"vivarium: 1\nkind: author-space\n";
    // A marker left by an attempt that did not get to record its first version is recorded now.
    let held = match super::create_new(rustix::fs::CWD, &marker, source) {
        Ok(()) => source.to_vec(),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => fs::read(&marker)?,
        Err(error) => return Err(error),
    };
    let files = [SavedFile::new(&marker, held)];
    if !matches!(super::record(root, &files, true), super::Outcome::Failed) {
        Ok(())
    } else {
        Err(io::Error::other(
            "the new space could not start its version history",
        ))
    }
}

/// Whether the space is one to give a repository to: one that is still coming gets its history from the copy.
fn owed_versions(root: &Path) -> io::Result<bool> {
    Ok(super::git::PHONE_GIT
        && entry_exists(&root.join("vivarium.yml"))?
        && !device::half_filled(root))
}

/// Gives a phone's space its repository, with a first version of everything it holds, before anything changes. The snapshots
/// the phone kept until then stay where they are. A space that has its history already is left as it is.
pub(crate) fn start_phone_versions(root: &Path) -> io::Result<()> {
    if !owed_versions(root)? {
        return Ok(());
    }
    if Git::new(root)
        .read(&["rev-parse", "--verify", "--quiet", "HEAD"], &[])
        .is_some()
    {
        return Ok(());
    }
    super::versions::files::mark_before_repository(root)?;
    initialize_versions(root)?;
    let held = super::tracked_files(root, &[])
        .ok_or_else(|| io::Error::other("the space's files could not be listed"))?;
    let files: Vec<_> = held
        .iter()
        .filter_map(|path| {
            let path = root.join(path);
            Some(SavedFile::new(&path, fs::read(&path).ok()?))
        })
        .collect();
    // Recorded in the repository alone: nothing here is news for the Mac the phone meets.
    match super::versions::record_batch(root, &files, true).0 {
        super::Outcome::Failed => Err(io::Error::other("the first version could not be recorded")),
        _ => Ok(()),
    }
}

pub(crate) fn initialize_versions(root: &Path) -> io::Result<()> {
    if Git::new(root).keeps() {
        return Ok(());
    }
    if let Some(parent) = root.parent() {
        reject_enclosing_repository(parent)?;
    }
    reject_nested_repositories(root)?;
    let directory = Directory::open(root)?;
    let staging = staging(root)?;
    if super::side::on_phone(root) {
        super::side::use_phone_side(staging.path());
    }
    Git::new(staging.path()).init()?;
    publish(&directory, &staging.path().join(".git"), Path::new(".git"))
}

fn reject_enclosing_repository(path: &Path) -> io::Result<()> {
    for parent in path.ancestors() {
        if entry_exists(&parent.join(".git"))? {
            return Err(io::Error::other("the folder is inside another repository"));
        }
    }
    Ok(())
}

fn reject_nested_repositories(path: &Path) -> io::Result<()> {
    let mut folders = vec![path.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_name().eq_ignore_ascii_case(".git") {
                return Err(io::Error::other("the folder already contains a repository"));
            }
            if entry.file_type()?.is_dir() {
                folders.push(entry.path());
            }
        }
    }
    Ok(())
}

fn entry_exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

pub(super) fn staging(parent: &Path) -> io::Result<tempfile::TempDir> {
    tempfile::Builder::new()
        .prefix(".vivarium-new-")
        .tempdir_in(parent)
}

pub(super) fn publish(parent: &Directory, from: &Path, to: &Path) -> io::Result<()> {
    let relative = from.strip_prefix(parent.path()).map_err(io::Error::other)?;
    if !parent.is_current() {
        return Err(io::Error::other("the author space moved during creation"));
    }
    if parent.has_name(to)? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    move_if_absent(parent.reopen()?.as_fd(), relative, to)?;
    Ok(())
}

impl Store {
    pub(crate) fn create_work(
        &mut self,
        root: &Path,
        name: &str,
        files: Vec<(PathBuf, String)>,
    ) -> io::Result<Vec<SavedFile>> {
        let directory = Directory::open(root)?;
        let staging = staging(root)?;
        for (path, source) in &files {
            let file = staging.path().join(path);
            if let Some(parent) = file.parent() {
                fs::create_dir_all(parent)?;
            }
            super::create_new(rustix::fs::CWD, &file, source.as_bytes())?;
        }
        publish(&directory, staging.path(), Path::new(name))?;
        let _staged = staging.keep();
        let work = root.join(name);
        let saved: Vec<_> = files
            .into_iter()
            .map(|(path, source)| SavedFile::new(&work.join(path), source.into_bytes()))
            .collect();
        if self.keeps_versions(root) {
            for file in &saved {
                self.remember_write(file.clone(), self.review_write(&file.path));
            }
        }
        Ok(saved)
    }

    /// What was just created is in its version: only those bytes stop waiting, what was saved since still waits.
    pub(crate) fn finish_creation(&mut self, files: &[SavedFile]) {
        for file in files {
            if let Some(bytes) = file.held() {
                self.versioned_as(&file.path, bytes);
            }
        }
    }
}

pub(crate) fn keeps_versions(root: &Path) -> bool {
    Git::new(root).keeps()
}

/// App settings live outside the author space and have their own atomic replacement.
pub(crate) fn save_app_setting(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("missing app config folder"))?;
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}
