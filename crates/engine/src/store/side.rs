//! The version history behind one interface: git on the Mac; on the phone, git through libgit2 and the file snapshots it had
//! before, which a build without libgit2 still keeps alone.
//!
//! Which side a space uses is told once, when the engine opens it (`use_phone_side`); every call that
//! records or reads a version asks `side(root)` and never names git or files itself. The git side is the
//! free functions of `versions`, unchanged. The files side starts no process.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use super::versions::{self, Outcome, Recovery, SavedFile, Version, files};
use super::{Directory, Stamp, WriteError};
use crate::base::trouble_log::{Level, Line, note};

/// The close of a part, as a history records it.
pub(crate) struct Close<'a> {
    pub(crate) subject: &'a str,
    pub(crate) branch: &'a str,
    pub(crate) id: &'a str,
    pub(crate) date: &'a str,
    /// The files the close wrote or changed, relative to the work.
    pub(crate) paths: &'a [&'a Path],
}

/// What the engine asks of a version history.
pub(crate) trait History: Sync {
    /// Whether the space keeps versions.
    fn keeps(&self, root: &Path) -> bool;
    /// The versions that changed `file`, newest first; none when the history could not be read.
    fn list(&self, root: &Path, file: &Path) -> Option<Vec<Version>>;
    /// What a version holds of `file`.
    fn bytes_of(&self, root: &Path, id: &str, file: &Path) -> Option<Vec<u8>>;
    /// Records the saved bytes that waited for the pause; says whether some were left out.
    fn record_batch(&self, root: &Path, files: &[SavedFile], expected: bool) -> (Outcome, bool);
    /// Makes versions of what `current` says a file has and of `selected` in its place, without writing the file.
    fn recover(
        &self,
        root: &Path,
        current: SavedFile,
        selected: Vec<u8>,
    ) -> Result<Recovery, WriteError>;
    /// Told once a recovery is in its file.
    fn recovered(&self, _root: &Path, _restored: SavedFile) {}
    /// Records `branch` (or `bytes`) as a version called `subject`.
    fn record_with(
        &self,
        root: &Path,
        work: &Directory,
        branch: &Path,
        subject: &str,
        date: &str,
        bytes: Option<Vec<u8>>,
    ) -> Option<String>;
    /// One version with all these files of the work, listed for each. With `key`, `holds_once` finds it.
    fn record_files(
        &self,
        root: &Path,
        work: &Directory,
        files: &[(PathBuf, Vec<u8>)],
        named: (&str, &str),
        key: Option<&str>,
    ) -> Option<String>;
    /// Whether the version kept once for `key` is there.
    fn holds_once(&self, root: &Path, key: &str) -> bool;
    /// Records the close of a part: `Some(true)` when recorded now, `Some(false)` when it already was.
    fn record_close(&self, root: &Path, work: &Directory, close: &Close<'_>) -> Option<bool>;
    /// Whether the close with this id was recorded.
    fn close_saved(&self, root: &Path, id: &str) -> bool;
}

struct GitSide;
struct FilesSide;
/// The phone's: real versions in the space's repository, as the Mac's. Each one is also noted as a file snapshot, which is what
/// the meeting with the Mac sends; the snapshots from before the repository are still listed and read.
struct PhoneSide;

impl History for PhoneSide {
    fn keeps(&self, root: &Path) -> bool {
        GitSide.keeps(root)
    }

    fn list(&self, root: &Path, file: &Path) -> Option<Vec<Version>> {
        let mut found = GitSide.list(root, file)?;
        found.extend(files::list_before_repository(root, file)?);
        Some(found)
    }

    fn bytes_of(&self, root: &Path, id: &str, file: &Path) -> Option<Vec<u8>> {
        GitSide
            .bytes_of(root, id, file)
            .or_else(|| files::bytes_of(root, id, file))
    }

    fn record_batch(&self, root: &Path, files: &[SavedFile], expected: bool) -> (Outcome, bool) {
        if let (Outcome::Failed, left_out) = files::record_batch(root, files) {
            return (Outcome::Failed, left_out);
        }
        GitSide.record_batch(root, files, expected)
    }

    fn recover(
        &self,
        root: &Path,
        current: SavedFile,
        selected: Vec<u8>,
    ) -> Result<Recovery, WriteError> {
        if files::record_batch(root, std::slice::from_ref(&current)).0 == Outcome::Failed {
            return Err(versions::version_refused());
        }
        GitSide.recover(root, current, selected)
    }

    fn recovered(&self, root: &Path, restored: SavedFile) {
        // The text is back by now: one the Mac is not told of as a version still reaches it as a changed file.
        if files::record_batch(root, &[restored]).0 == Outcome::Failed {
            note(Level::Warn, Line::new("versions", "restored-not-noted"));
        }
    }

    fn record_with(
        &self,
        root: &Path,
        work: &Directory,
        branch: &Path,
        subject: &str,
        date: &str,
        bytes: Option<Vec<u8>>,
    ) -> Option<String> {
        let version = GitSide.record_with(root, work, branch, subject, date, bytes.clone())?;
        files::record_with(root, work, branch, subject, date, bytes)?;
        Some(version)
    }

    fn record_files(
        &self,
        root: &Path,
        work: &Directory,
        files: &[(PathBuf, Vec<u8>)],
        named: (&str, &str),
        key: Option<&str>,
    ) -> Option<String> {
        let version = GitSide.record_files(root, work, files, named, key)?;
        files::record_files(root, work, files, named, key)?;
        Some(version)
    }

    fn holds_once(&self, root: &Path, key: &str) -> bool {
        GitSide.holds_once(root, key) || files::holds_once(root, key)
    }

    fn record_close(&self, root: &Path, work: &Directory, close: &Close<'_>) -> Option<bool> {
        if files::close_before_repository(root, close.id) {
            return Some(false);
        }
        let recorded = GitSide.record_close(root, work, close)?;
        FilesSide.record_close(root, work, close)?;
        Some(recorded)
    }

    fn close_saved(&self, root: &Path, id: &str) -> bool {
        GitSide.close_saved(root, id) || files::close_before_repository(root, id)
    }
}

impl History for GitSide {
    fn keeps(&self, root: &Path) -> bool {
        super::git::Git::new(root).keeps()
    }

    fn list(&self, root: &Path, file: &Path) -> Option<Vec<Version>> {
        versions::list(root, file)
    }

    fn bytes_of(&self, root: &Path, id: &str, file: &Path) -> Option<Vec<u8>> {
        versions::bytes_of(root, id, file)
    }

    fn record_batch(&self, root: &Path, files: &[SavedFile], expected: bool) -> (Outcome, bool) {
        versions::record_batch(root, files, expected)
    }

    fn recover(
        &self,
        root: &Path,
        current: SavedFile,
        selected: Vec<u8>,
    ) -> Result<Recovery, WriteError> {
        versions::recover(root, current, selected)
    }

    fn record_with(
        &self,
        root: &Path,
        work: &Directory,
        branch: &Path,
        subject: &str,
        date: &str,
        bytes: Option<Vec<u8>>,
    ) -> Option<String> {
        versions::record_with(root, work, branch, subject, date, bytes)
    }

    fn record_files(
        &self,
        root: &Path,
        work: &Directory,
        files: &[(PathBuf, Vec<u8>)],
        named: (&str, &str),
        key: Option<&str>,
    ) -> Option<String> {
        versions::record_files(root, work, files, named, key)
    }

    fn holds_once(&self, root: &Path, key: &str) -> bool {
        versions::holds_once(root, key)
    }

    fn record_close(&self, root: &Path, work: &Directory, close: &Close<'_>) -> Option<bool> {
        let Close {
            subject,
            branch,
            id,
            date,
            paths,
        } = *close;
        versions::record_close(root, work, subject, branch, id, date, paths)
    }

    fn close_saved(&self, root: &Path, id: &str) -> bool {
        versions::close_saved(root, id)
    }
}

impl History for FilesSide {
    fn keeps(&self, root: &Path) -> bool {
        files::keeps(root)
    }

    fn list(&self, root: &Path, file: &Path) -> Option<Vec<Version>> {
        files::list(root, file)
    }

    fn bytes_of(&self, root: &Path, id: &str, file: &Path) -> Option<Vec<u8>> {
        files::bytes_of(root, id, file)
    }

    fn record_batch(&self, root: &Path, files: &[SavedFile], _expected: bool) -> (Outcome, bool) {
        files::record_batch(root, files)
    }

    /// Only git takes a version back.
    fn recover(&self, _: &Path, _: SavedFile, _: Vec<u8>) -> Result<Recovery, WriteError> {
        Err(versions::version_refused())
    }

    fn record_with(
        &self,
        root: &Path,
        work: &Directory,
        branch: &Path,
        subject: &str,
        date: &str,
        bytes: Option<Vec<u8>>,
    ) -> Option<String> {
        files::record_with(root, work, branch, subject, date, bytes)
    }

    fn record_files(
        &self,
        root: &Path,
        work: &Directory,
        files: &[(PathBuf, Vec<u8>)],
        named: (&str, &str),
        key: Option<&str>,
    ) -> Option<String> {
        files::record_files(root, work, files, named, key)
    }

    fn holds_once(&self, root: &Path, key: &str) -> bool {
        files::holds_once(root, key)
    }

    fn record_close(&self, root: &Path, work: &Directory, close: &Close<'_>) -> Option<bool> {
        files::record_close(root, work, close.subject, close.id, close.date, close.paths)
    }

    fn close_saved(&self, root: &Path, id: &str) -> bool {
        files::close_saved(root, id)
    }
}

fn phone_spaces() -> &'static Mutex<BTreeSet<PathBuf>> {
    static SPACES: OnceLock<Mutex<BTreeSet<PathBuf>>> = OnceLock::new();
    SPACES.get_or_init(Mutex::default)
}

/// From now on the space at `root` is a phone's: no process runs for it.
pub(crate) fn use_phone_side(root: &Path) {
    phone_spaces()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(root.to_path_buf());
}

/// Whether the space at `root` is a phone's.
pub(crate) fn on_phone(root: &Path) -> bool {
    phone_spaces()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(root)
}

/// Puts a recovery in its file and tells the history that made its versions.
pub(crate) fn put_back(recovery: Recovery) -> Result<Stamp, WriteError> {
    let space = recovery.space.clone();
    let restored = SavedFile::new(&recovery.path, recovery.selected.clone());
    let stamp = recovery.put()?;
    side(&space).recovered(&space, restored);
    Ok(stamp)
}

/// The history the space at `root` uses.
pub(crate) fn side(root: &Path) -> &'static dyn History {
    match (on_phone(root), super::git::PHONE_GIT) {
        (true, true) => &PhoneSide,
        (true, false) => &FilesSide,
        (false, _) => &GitSide,
    }
}
