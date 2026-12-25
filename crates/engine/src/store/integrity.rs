//! Records the open work and checks each change against the store's actual writes.

use std::collections::BTreeMap;
use std::fs::Metadata;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use super::{Directory, SavedFile, index, review};
use crate::engine::lock;

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileState {
    hash: [u8; 32],
    // ctime changes even when someone restores the bytes and sets the old mtime.
    changed: (i64, i64),
    identity: (u64, u64),
}

type Files = BTreeMap<PathBuf, FileState>;

/// What a folder of the work was at a scan. Moving a folder away and putting it back changes nothing in
/// the files inside it, but it changes the folder's own change time without changing what it holds.
#[derive(Clone, Copy, PartialEq, Eq)]
struct FolderState {
    identity: (u64, u64),
    changed: (i64, i64),
    modified: (i64, i64),
}

type Folders = BTreeMap<PathBuf, FolderState>;

#[derive(Default)]
struct Expected {
    files: Option<Files>,
    /// The folders as the last scan found them.
    folders: Folders,
    changed_outside: bool,
}

pub(crate) struct ReviewIntegrity {
    root: Directory,
    expected: Mutex<Expected>,
}

pub(super) struct ReviewWrite {
    audit: Arc<ReviewIntegrity>,
    path: PathBuf,
    before: io::Result<Option<FileState>>,
}

impl ReviewIntegrity {
    pub(super) fn new(root: Directory) -> Self {
        Self {
            root,
            expected: Mutex::default(),
        }
    }

    pub(crate) fn check(&self, stop: &CancellationToken) -> io::Result<()> {
        self.compare(stop, false)
    }

    pub(crate) fn check_changes(&self, stop: &CancellationToken) -> io::Result<()> {
        self.compare(stop, true)
    }

    fn compare(&self, stop: &CancellationToken, reuse_hashes: bool) -> io::Result<()> {
        // Use the same lock as branch saves and review sidecar writes.
        let _files = review::lock_at(&self.root)?;
        let mut observed = BTreeMap::new();
        let mut folders = Folders::new();
        let mut expected = lock(&self.expected);
        let cached = expected.files.as_ref().filter(|_| reuse_hashes);
        self.scan(Path::new(""), (&mut observed, &mut folders), cached, stop)?;
        if !self.root.is_current()
            || expected.changed_outside
            || expected
                .files
                .as_ref()
                .is_some_and(|files| *files != observed)
            || expected.files.is_some() && moved(&expected.folders, &folders)
        {
            expected.changed_outside = true;
            return Err(io::Error::other(
                "the work changed outside Vivarium during review",
            ));
        }
        expected.files = Some(observed);
        expected.folders = folders;
        Ok(())
    }

    pub(super) fn writing(self: &Arc<Self>, absolute: &Path) -> Option<ReviewWrite> {
        let path = absolute.strip_prefix(self.root.path()).ok()?;
        if !visible_path(path) || !can_write(path) {
            return None;
        }
        Some(ReviewWrite {
            audit: self.clone(),
            path: path.to_owned(),
            before: self.file(path, None, &CancellationToken::new()),
        })
    }

    fn scan(
        &self,
        folder: &Path,
        (files, folders): (&mut Files, &mut Folders),
        cached: Option<&Files>,
        stop: &CancellationToken,
    ) -> io::Result<()> {
        for (name, directory) in self.root.entries(folder)? {
            check_running(stop)?;
            let path = folder.join(name);
            if !visible_path(&path) || index::is_cache_file(&path) {
                continue;
            }
            if directory {
                self.note_folder(&path, folders)?;
                self.scan(&path, (files, folders), cached, stop)?;
            } else {
                self.note_file(path, files, cached, stop)?;
            }
        }
        Ok(())
    }

    fn note_file(
        &self,
        path: PathBuf,
        files: &mut Files,
        cached: Option<&Files>,
        stop: &CancellationToken,
    ) -> io::Result<()> {
        let known = cached.and_then(|files| files.get(&path));
        if let Some(state) = self.file(&path, known, stop)? {
            files.insert(path, state);
        }
        Ok(())
    }

    fn note_folder(&self, path: &Path, folders: &mut Folders) -> io::Result<()> {
        let meta = self.root.directory_metadata(path)?;
        folders.insert(path.to_owned(), FolderState::new(&meta));
        Ok(())
    }

    fn file(
        &self,
        path: &Path,
        cached: Option<&FileState>,
        stop: &CancellationToken,
    ) -> io::Result<Option<FileState>> {
        match self.root.open_regular(path) {
            Ok(mut file) => {
                let meta = file.metadata()?;
                if let Some(state) = cached.filter(|state| state.matches(&meta)) {
                    return Ok(Some(*state));
                }
                let hash = hash_file(&mut file, stop)?;
                let state = FileState::new(&meta, hash);
                if !state.matches(&file.metadata()?) {
                    return Err(io::Error::other("a work file changed while being checked"));
                }
                Ok(Some(state))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// Whether a folder both scans saw is another one, or was moved and put back since the first: its change
/// time moved on while what it holds did not (adding or removing an entry moves both).
fn moved(before: &Folders, now: &Folders) -> bool {
    before.iter().any(|(path, was)| {
        now.get(path).is_some_and(|is| {
            was.identity != is.identity
                || (was.changed != is.changed && was.modified == is.modified)
        })
    })
}

fn hash_file(file: &mut std::fs::File, stop: &CancellationToken) -> io::Result<[u8; 32]> {
    let mut digest = Sha256::new();
    let mut buffer = [0; 8192];
    loop {
        check_running(stop)?;
        let count = file.read(&mut buffer)?;
        if count == 0 {
            return Ok(digest.finalize().into());
        }
        digest.update(&buffer[..count]);
    }
}

fn check_running(stop: &CancellationToken) -> io::Result<()> {
    if stop.is_cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    Ok(())
}

impl ReviewWrite {
    pub(super) fn appended(self, written: &SavedFile, prior_hash: [u8; 32]) {
        let matches = self.before.as_ref().is_ok_and(|before| {
            before
                .as_ref()
                .map_or_else(|| digest(b""), |state| state.hash)
                == prior_hash
        });
        if !matches {
            lock(&self.audit.expected).changed_outside = true;
        }
        self.record(Some(written));
    }

    pub(super) fn record(self, written: Option<&SavedFile>) {
        let mut expected = lock(&self.audit.expected);
        let Some(files) = &mut expected.files else {
            return;
        };
        let observed = self.audit.file(&self.path, None, &CancellationToken::new());
        let proved = self
            .before
            .as_ref()
            .is_ok_and(|before| before.as_ref() == files.get(&self.path))
            && observed.as_ref().is_ok_and(|state| {
                state.as_ref().map(|state| state.hash) == written.map(SavedFile::digest)
            });
        if !proved {
            expected.changed_outside = true;
            return;
        }
        if let Ok(Some(state)) = observed {
            files.insert(self.path, state);
        } else {
            files.remove(&self.path);
        }
    }
}

impl FolderState {
    fn new(meta: &Metadata) -> Self {
        Self {
            identity: (meta.dev(), meta.ino()),
            changed: change_time(meta),
            modified: (meta.mtime(), meta.mtime_nsec()),
        }
    }
}

impl FileState {
    fn matches(self, meta: &Metadata) -> bool {
        self.changed == change_time(meta) && self.identity == (meta.dev(), meta.ino())
    }

    fn new(meta: &Metadata, hash: [u8; 32]) -> Self {
        Self {
            hash,
            changed: change_time(meta),
            identity: (meta.dev(), meta.ino()),
        }
    }
}

fn change_time(meta: &Metadata) -> (i64, i64) {
    (meta.ctime(), meta.ctime_nsec())
}

/// The lists of proposals a run's own tool keeps in `.vivarium/`, through the store, while the run goes on.
const PROPOSAL_LISTS: [&str; 2] = ["presence.json", "paragraph-proposals.json"];

/// What the author decides about the work from the app, a run going on or not: none of it is prose, and only the app writes it.
const AUTHORS_LISTS: [&str; 7] = [
    crate::metrics_aside::AT,
    crate::language::IGNORED_FILE,
    crate::kit::WORK_TYPES,
    crate::engine::MAP_PINS,
    crate::index::KEPT_ALIASES,
    crate::archived_roots::DISMISSED,
    crate::tree::LOCATIONS,
];

fn can_write(path: &Path) -> bool {
    let Ok(metadata) = path.strip_prefix(".vivarium") else {
        return true;
    };
    metadata == Path::new("decisions.jsonl")
        || metadata == Path::new(review::MENTION_DISMISSALS)
        || AUTHORS_LISTS.iter().any(|list| path == Path::new(list))
        // The team's layer: the journal of what each run did, and what the author accepts for it.
        || metadata.starts_with("agent")
        || PROPOSAL_LISTS
            .iter()
            .any(|list| metadata == Path::new(list))
        || [
            "leaves",
            "comment-anchors",
            "comment-decisions",
            "conversations",
            "close",
            "propagation",
            "canon",
        ]
        .iter()
        .any(|folder| {
            metadata
                .strip_prefix(folder)
                .is_ok_and(|sidecar| sidecar.extension().is_some_and(|ext| ext == "json"))
        })
}

fn visible_path(path: &Path) -> bool {
    path.components().enumerate().all(|(index, part)| {
        matches!(part, Component::Normal(name) if
            !name.as_encoded_bytes().starts_with(b".") || (index == 0 && name == ".vivarium"))
    })
}

pub(super) fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Store, hash};

    #[test]
    fn review_5_detects_reverted_prose_changes_and_accepts_store_writes() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        let prose = work.path().join("draft.md");
        std::fs::write(&prose, b"First")?;
        let mut store = Store::default();
        let check = store.review_integrity(Directory::open(work.path())?);
        check.check(&CancellationToken::new())?;
        assert!(store.write(&prose, b"Second", &hash(b"First")).is_ok());
        check.check(&CancellationToken::new())?;
        std::fs::write(&prose, b"Third")?;
        std::fs::write(&prose, b"Second")?;
        assert!(check.check(&CancellationToken::new()).is_err());
        Ok(())
    }

    #[test]
    fn review_5_audits_other_branches_leaves_and_ignores_private_directories() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        let sidecars = work.path().join(".vivarium/leaves");
        let private = work.path().join(".private");
        std::fs::create_dir_all(&sidecars)?;
        std::fs::create_dir(&private)?;
        let other = sidecars.join("other.md.json");
        std::fs::write(&other, b"[]")?;
        let mut store = Store::default();
        let check = store.review_integrity(Directory::open(work.path())?);
        check.check(&CancellationToken::new())?;
        std::fs::write(private.join("secret"), b"ignored")?;
        check.check(&CancellationToken::new())?;
        std::fs::write(other, b"{}")?;
        assert!(check.check(&CancellationToken::new()).is_err());
        Ok(())
    }
    // agent-run-layer-7
    #[test]
    fn review_5_a_folder_moved_away_and_put_back_between_two_scans_is_a_change() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        let chapter = work.path().join("chapter");
        std::fs::create_dir(&chapter)?;
        std::fs::write(chapter.join("part.md"), b"Parte")?;
        let mut store = Store::default();
        let check = store.review_integrity(Directory::open(work.path())?);
        let stop = CancellationToken::new();
        check.check(&stop)?;
        check.check_changes(&stop)?;
        let aside = work.path().join("aside");
        std::fs::rename(&chapter, &aside)?;
        std::fs::rename(&aside, &chapter)?;
        assert_eq!(std::fs::read(chapter.join("part.md"))?, b"Parte");
        assert!(check.check_changes(&stop).is_err());
        Ok(())
    }

    #[test]
    fn review_5_a_folder_that_gains_and_loses_entries_between_scans_is_no_change() -> io::Result<()>
    {
        let work = tempfile::tempdir()?;
        let chapter = work.path().join("chapter");
        std::fs::create_dir(&chapter)?;
        std::fs::write(chapter.join("part.md"), b"Parte")?;
        let check = Store::default().review_integrity(Directory::open(work.path())?);
        let stop = CancellationToken::new();
        check.check(&stop)?;
        // The system and the app leave and take away hidden files and caches all the time.
        std::fs::write(chapter.join(".DS_Store"), b"x")?;
        check.check_changes(&stop)?;
        std::fs::remove_file(chapter.join(".DS_Store"))?;
        check.check_changes(&stop)
    }

    #[test]
    fn review_5_a_store_write_in_a_folder_between_scans_is_no_change() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        let chapter = work.path().join("chapter");
        std::fs::create_dir(&chapter)?;
        std::fs::write(chapter.join("part.md"), b"Parte")?;
        let mut store = Store::default();
        let check = store.review_integrity(Directory::open(work.path())?);
        let stop = CancellationToken::new();
        check.check(&stop)?;
        assert!(
            store
                .write(&chapter.join("part.md"), b"Otra", &hash(b"Parte"))
                .is_ok()
        );
        check.check_changes(&stop)?;
        check.check(&stop)
    }

    #[test]
    fn review_5_what_the_author_decides_in_the_app_is_no_change_but_another_programs_is()
    -> io::Result<()> {
        let work = tempfile::tempdir()?;
        std::fs::create_dir(work.path().join(".vivarium"))?;
        for list in AUTHORS_LISTS {
            std::fs::write(work.path().join(list), b"{}")?;
        }
        let mut store = Store::default();
        let check = store.review_integrity(Directory::open(work.path())?);
        let stop = CancellationToken::new();
        check.check(&stop)?;
        for list in AUTHORS_LISTS {
            let written = store.write(&work.path().join(list), b"[]", &hash(b"{}"));
            assert!(written.is_ok(), "{list}");
            assert!(check.check(&stop).is_ok(), "{list}");
        }
        std::fs::write(work.path().join(crate::language::IGNORED_FILE), b"{}")?;
        assert!(check.check(&stop).is_err());
        Ok(())
    }

    #[test]
    fn discuss_1_allows_the_store_to_update_another_branchs_leaves() -> io::Result<()> {
        let work = tempfile::tempdir()?;
        let sidecars = work.path().join(".vivarium/leaves");
        std::fs::create_dir_all(&sidecars)?;
        let other = sidecars.join("other.md.json");
        std::fs::write(&other, b"[]")?;
        let mut store = Store::default();
        let check = store.review_integrity(Directory::open(work.path())?);
        let stop = CancellationToken::new();
        check.check(&stop)?;
        assert!(store.write(&other, b"{}", &hash(b"[]")).is_ok());
        check.check(&stop)
    }

    #[test]
    fn canon_4_an_attributions_proposals_may_change_through_the_store_and_only_through_it()
    -> io::Result<()> {
        let work = tempfile::tempdir()?;
        let mut store = Store::default();
        let check = store.review_integrity(Directory::open(work.path())?);
        let stop = CancellationToken::new();
        check.check(&stop)?;
        let at = Path::new(".vivarium/canon/noche.md.json");
        store.create_inside(&Directory::open(work.path())?, at, b"{}", true)?;
        check.check(&stop)?;
        std::fs::write(work.path().join(at), b"[]")?;
        assert!(check.check(&stop).is_err());
        Ok(())
    }

    #[test]
    fn prepare_view_3_a_runs_own_proposal_list_may_change_through_the_store_and_only_through_it()
    -> io::Result<()> {
        for list in PROPOSAL_LISTS {
            let work = tempfile::tempdir()?;
            let mut store = Store::default();
            let check = store.review_integrity(Directory::open(work.path())?);
            let stop = CancellationToken::new();
            check.check(&stop)?;
            let at = Path::new(".vivarium").join(list);
            store.create_inside(&Directory::open(work.path())?, &at, b"[]", true)?;
            check.check(&stop)?;
            std::fs::write(work.path().join(&at), b"{}")?;
            assert!(check.check(&stop).is_err(), "{list}");
        }
        Ok(())
    }

    // Between two readings of the same part the first one's entry goes to the journal, and the author may
    // accept a memory meanwhile: neither is somebody else's change.
    #[test]
    fn review_5_the_teams_layer_may_change_through_the_store_and_only_through_it() -> io::Result<()>
    {
        for file in ["journal/2026-12-24.md", "outcomes.jsonl", "memory/ritmo.md"] {
            let work = tempfile::tempdir()?;
            let mut store = Store::default();
            let check = store.review_integrity(Directory::open(work.path())?);
            let stop = CancellationToken::new();
            check.check(&stop)?;
            let at = Path::new(".vivarium/agent").join(file);
            store.create_inside(&Directory::open(work.path())?, &at, b"One", true)?;
            check.check(&stop)?;
            std::fs::write(work.path().join(&at), b"Another")?;
            assert!(check.check(&stop).is_err(), "{file}");
        }
        Ok(())
    }

    #[test]
    fn review_5_an_app_append_does_not_hide_an_outside_edit_to_the_decision_log() -> io::Result<()>
    {
        let work = tempfile::tempdir()?;
        let mut store = Store::default();
        let decision = crate::store::Decision {
            date: "2026-12-10",
            branch: "draft.md",
            action: crate::store::Action::Copy,
        };
        let check = store.review_integrity(Directory::open(work.path())?);
        let stop = CancellationToken::new();
        check.check(&stop)?;
        store.append_decision(work.path(), &decision)?;
        check.check(&stop)?;
        let log = work.path().join(".vivarium/decisions.jsonl");
        std::fs::write(&log, b"{}\n")?;
        store.append_decision(work.path(), &decision)?;
        assert!(check.check(&stop).is_err());
        assert!(std::fs::read(&log)?.starts_with(b"{}\n"));
        Ok(())
    }
}
