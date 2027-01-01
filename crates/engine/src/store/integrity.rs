//! Records the open work and checks each change against the store's actual writes.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::Metadata;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use vivarium_core::composed;

use super::{Directory, SavedFile, index, review};
use crate::base::locks::lock;
use crate::base::reads;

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
    /// How many changes of the store have begun and are not told yet.
    under_way: usize,
}

pub(crate) struct ReviewIntegrity {
    root: Directory,
    expected: Mutex<Expected>,
    /// Rings when a change of the store is over.
    settled: Condvar,
}

/// A change the store is making. A scan waits for it, so that none finds a file halfway between what it was and what is told of it,
/// whether or not whoever writes holds the lock of the work's files.
struct UnderWay(Arc<ReviewIntegrity>);

pub(super) struct ReviewWrite {
    change: UnderWay,
    path: PathBuf,
    before: io::Result<Option<FileState>>,
}

/// What the store takes from one place to another, a file or a folder with all it holds.
pub(super) struct ReviewMove {
    change: UnderWay,
    /// Where it was and where it goes, for each of the two that is in the work.
    from: Option<PathBuf>,
    to: Option<PathBuf>,
    /// Its files by their place in it, or None when one was not as the last scan left it.
    held: Option<Vec<(PathBuf, FileState)>>,
}

impl ReviewIntegrity {
    pub(super) fn new(root: Directory) -> Self {
        Self {
            root,
            expected: Mutex::default(),
            settled: Condvar::new(),
        }
    }

    /// The first look records the work; each one after it fails if anything but the store has changed it.
    /// Only a file whose identity or change time is not the recorded one is read again, so that a long
    /// look does not keep a save waiting.
    pub(crate) fn check(&self, stop: &CancellationToken) -> io::Result<()> {
        // Use the same lock as branch saves and review sidecar writes.
        let _files = review::lock_at(&self.root)?;
        let mut observed = BTreeMap::new();
        let mut folders = Folders::new();
        let mut expected = self
            .settled
            .wait_while(lock(&self.expected), |expected| expected.under_way > 0)
            .unwrap_or_else(PoisonError::into_inner);
        let cached = expected.files.as_ref();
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

    /// The store is about to write here. It is the one way in for what the author does and for what the run proposes, so nothing it
    /// writes is a change outside Vivarium, whichever record of the work it is.
    pub(super) fn writing(self: &Arc<Self>, absolute: &Path) -> Option<ReviewWrite> {
        let path = self.as_listed(&self.inside(absolute)?);
        let change = UnderWay::begin(self);
        let before = self.file(&path, None, &CancellationToken::new());
        Some(ReviewWrite {
            change,
            path,
            before,
        })
    }

    /// The same, for what the store is about to take from one place to another where nothing is.
    pub(super) fn moving(self: &Arc<Self>, from: &Path, to: &Path) -> Option<ReviewMove> {
        let (was, goes) = (self.inside(from), self.inside(to));
        if was.is_none() && goes.is_none() {
            return None;
        }
        let change = UnderWay::begin(self);
        // What moves is known by the name it has; the name it takes is the one the move gives it.
        let was = was.map(|path| self.as_listed(&path));
        let goes = goes.map(|path| match (path.parent(), path.file_name()) {
            (Some(folder), Some(name)) => self.as_listed(folder).join(name),
            _ => path,
        });
        let held = match &was {
            Some(place) => self.held_at(place),
            // A file of another work, which this scan does not know.
            None => state_of(from).map(|state| vec![(PathBuf::new(), state)]),
        };
        Some(ReviewMove {
            change,
            from: was,
            to: goes,
            held,
        })
    }

    /// Where `absolute` is in the work, when a scan looks at it.
    fn inside(&self, absolute: &Path) -> Option<PathBuf> {
        let path = absolute.strip_prefix(self.root.path()).ok()?;
        looked_at(path).then(|| path.to_owned())
    }

    /// `path` as the folders of the work list it, which is how a scan knows it: a Mac opens a name however its accents
    /// are written.
    fn as_listed(&self, path: &Path) -> PathBuf {
        let mut listed = PathBuf::new();
        for part in path.components() {
            let part = part.as_os_str();
            let other = part
                .to_str()
                .and_then(|name| self.other_form(&listed, name));
            listed.push(other.as_deref().unwrap_or(part));
        }
        listed
    }

    /// The name in `folder` that is `name` with its accents written the other way, when none is it byte for byte.
    fn other_form(&self, folder: &Path, name: &str) -> Option<OsString> {
        if name.is_ascii() {
            return None;
        }
        let entries = self.root.entries(folder).ok()?;
        if entries.iter().any(|(listed, _)| listed == name) {
            return None;
        }
        let written = composed(name);
        entries
            .into_iter()
            .map(|(listed, _)| listed)
            .find(|listed| listed.to_str().is_some_and(|it| composed(it) == written))
    }

    /// The files the last scan found at `place` or below it, if each is still the one it found.
    fn held_at(&self, place: &Path) -> Option<Vec<(PathBuf, FileState)>> {
        let expected = lock(&self.expected);
        let files = expected.files.iter().flatten();
        files
            .filter_map(|(path, was)| Some((path, path.strip_prefix(place).ok()?, was)))
            .map(|(path, below, was)| {
                let now = self
                    .root
                    .open_regular(path)
                    .and_then(|file| file.metadata());
                now.is_ok_and(|now| was.matches(&now))
                    .then(|| (below.to_owned(), *was))
            })
            .collect()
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
            if !looked_at(&path) {
                continue;
            }
            if directory {
                match self.scan_folder(path, (files, folders), cached, stop) {
                    // Gone since it was listed: what it held, if it held anything, is missing from what is seen.
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    seen => seen?,
                }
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

    /// Notes a folder that holds a file. An empty one comes and goes with what the store puts in it.
    fn scan_folder(
        &self,
        path: PathBuf,
        (files, folders): (&mut Files, &mut Folders),
        cached: Option<&Files>,
        stop: &CancellationToken,
    ) -> io::Result<()> {
        let state = FolderState::new(&self.root.directory_metadata(&path)?);
        let found = files.len();
        self.scan(&path, (files, folders), cached, stop)?;
        if files.len() > found {
            folders.insert(path, state);
        }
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
                reads::note_file(&self.root.path().join(path));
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

/// Whether a folder both scans saw was moved and put back since the first: its change time moved on while
/// what it holds did not (adding or removing an entry moves both). One made again in its place is told by its
/// files, which are others or have changed too.
fn moved(before: &Folders, now: &Folders) -> bool {
    before.iter().any(|(path, was)| {
        now.get(path).is_some_and(|is| {
            was.identity == is.identity && was.changed != is.changed && was.modified == is.modified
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

/// What a file is, wherever it is.
fn state_of(path: &Path) -> Option<FileState> {
    let mut file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    let hash = hash_file(&mut file, &CancellationToken::new()).ok()?;
    Some(FileState::new(&meta, hash))
}

impl UnderWay {
    fn begin(audit: &Arc<ReviewIntegrity>) -> Self {
        lock(&audit.expected).under_way += 1;
        Self(audit.clone())
    }
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        lock(&self.0.expected).under_way -= 1;
        self.0.settled.notify_all();
    }
}

impl ReviewMove {
    /// It is at its new place: the run expects it there from now on, and nothing at the old one.
    pub(super) fn done(self) {
        let mut expected = lock(&self.change.0.expected);
        let Expected {
            files: Some(files),
            folders,
            changed_outside,
            ..
        } = &mut *expected
        else {
            return;
        };
        let at = |path: &Path, place: &Option<PathBuf>| {
            place.as_ref().is_some_and(|place| path.starts_with(place))
        };
        files.retain(|path, _| !at(path, &self.from));
        // Its folders have changed with it: the next scan takes them as it finds them.
        folders.retain(|path, _| !at(path, &self.from) && !at(path, &self.to));
        match self.arrived() {
            Some(arrived) if !files.keys().any(|path| at(path, &self.to)) => files.extend(arrived),
            _ => *changed_outside = true,
        }
    }

    /// Its files at the new place, when they are the ones it held. None of them is in the work when it left it.
    fn arrived(&self) -> Option<Files> {
        let held = self.held.as_ref()?;
        let Some(to) = &self.to else {
            return Some(Files::new());
        };
        let look = |(below, was): &(PathBuf, FileState)| {
            let path: PathBuf = to.components().chain(below.components()).collect();
            let now = self
                .change
                .0
                .file(&path, Some(was), &CancellationToken::new());
            let now = now.ok()??;
            (now.hash == was.hash && now.identity == was.identity).then_some((path, now))
        };
        held.iter().map(look).collect()
    }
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
            lock(&self.change.0.expected).changed_outside = true;
        }
        self.record(Some(written));
    }

    pub(super) fn record(self, written: Option<&SavedFile>) {
        let audit = &self.change.0;
        let mut expected = lock(&audit.expected);
        let Some(files) = &mut expected.files else {
            return;
        };
        let observed = audit.file(&self.path, None, &CancellationToken::new());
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
        files.remove(&self.path);
        // Writing over a file may have given its name the other form.
        if let Ok(Some(state)) = observed {
            files.insert(audit.as_listed(&self.path), state);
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

/// Whether a scan looks at what is here: hidden files and the index, which is made from the others, are not the work.
fn looked_at(path: &Path) -> bool {
    let visible = path.components().enumerate().all(|(index, part)| {
        matches!(part, Component::Normal(name) if
            !name.as_encoded_bytes().starts_with(b".") || (index == 0 && name == ".vivarium"))
    });
    visible && !index::is_cache_file(path)
}

pub(super) fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store;
    use crate::store::branch_records::BranchRecord;
    use crate::store::{
        Action, Change, Decision, Store, WriteError, hash, on_aside_read, review::sidecar,
    };

    /// A space with a work the run reads: a part, another in a folder, and the notes of the first.
    struct Read {
        _folder: tempfile::TempDir,
        space: Directory,
        work: Directory,
        store: Store,
        check: Arc<ReviewIntegrity>,
    }

    impl Read {
        fn new() -> io::Result<Self> {
            Self::with(("branches/Ep1/Two.md", "Two"))
        }

        /// The same, with one file more.
        fn with(more: (&str, &str)) -> io::Result<Self> {
            let folder = tempfile::tempdir()?;
            let root = folder.path().join("work");
            for (path, text) in [
                ("branches/part.md", "Part"),
                ("branches/Ep1/One.md", "One"),
                ("branches/Ep1/Two.md", "Two"),
                (".vivarium/leaves/branches/part.md.json", "[]"),
                more,
            ] {
                let path = root.join(path);
                path.parent().map(std::fs::create_dir_all).transpose()?;
                std::fs::write(path, text)?;
            }
            std::fs::create_dir(folder.path().join("other"))?;
            std::fs::write(folder.path().join("other/part.md"), "Other")?;
            let mut store = Store::default();
            let work = Directory::open(&root)?;
            let check = store.review_integrity(work.clone());
            check.check(&CancellationToken::new())?;
            Ok(Self {
                space: Directory::open(folder.path())?,
                _folder: folder,
                work,
                store,
                check,
            })
        }

        fn at(&self, path: &str) -> PathBuf {
            self.work.path().join(path)
        }

        /// Whether the run goes on.
        fn unchanged(&self) -> bool {
            self.check.check(&CancellationToken::new()).is_ok()
        }
    }

    type Way = fn(&mut Read) -> Result<(), WriteError>;
    type OtherProgram = fn(&Read) -> io::Result<()>;

    /// Every way the store has of changing the files of a work.
    const WAYS: [(&str, Way); 19] = [
        ("write", |on| {
            let path = on.at("branches/part.md");
            on.store.write(&path, b"New", &hash(b"Part"))
        }),
        ("write_in", |on| {
            let base = hash(b"Part");
            on.store
                .write_in(&on.work, Path::new("branches/part.md"), b"New", &base)
        }),
        ("write_inside", |on| {
            let base = hash(b"One");
            on.store
                .write_inside(&on.work, Path::new("branches/Ep1/One.md"), b"New", &base)
        }),
        ("write_proposal", |on| {
            let base = hash(b"Part");
            on.store
                .write_proposal(&on.work, Path::new("branches/part.md"), b"New", Some(&base))
        }),
        ("write_proposal, a new file", |on| {
            on.store
                .write_proposal(&on.work, Path::new("branches/new.md"), b"New", None)
        }),
        ("create", |on| {
            let path = on.at("branches/new.md");
            Ok(on.store.create(&path, b"New")?)
        }),
        ("create_inside", |on| {
            let at = Path::new("branches/Ep2/new.md");
            Ok(on.store.create_inside(&on.work, at, b"New", true)?)
        }),
        ("archive", |on| {
            let (from, to) = (on.at("branches/part.md"), on.at("branches/kept/part.md"));
            Ok(on.store.archive(&from, &to)?)
        }),
        ("move_inside", |on| {
            let to = Path::new(".vivarium/removed/part.md");
            Ok(on
                .store
                .move_inside(&on.work, Path::new("branches/part.md"), to)?)
        }),
        ("discard_inside", |on| {
            let base = hash(b"Part");
            on.store
                .discard_inside(&on.work, Path::new("branches/part.md"), &base)
        }),
        ("remove", |on| {
            let path = on.at("branches/part.md");
            on.store.remove(&path, &hash(b"Part"))
        }),
        ("relocate", |on| {
            let (from, to) = ("work/branches/part.md", "work/branches/Ep1/part.md");
            Ok(on.store.relocate(&on.space, from, to)?)
        }),
        ("relocate, a name and its folder in another case", |on| {
            let (from, to) = ("work/branches/Ep1/One.md", "work/branches/ep1/one.md");
            Ok(on.store.relocate(&on.space, from, to)?)
        }),
        ("relocate, from another work", |on| {
            let (from, to) = ("other/part.md", "work/branches/Ep1/part.md");
            Ok(on.store.relocate(&on.space, from, to)?)
        }),
        ("relocate, to another work", |on| {
            let (from, to) = ("work/branches/part.md", "other/new.md");
            Ok(on.store.relocate(&on.space, from, to)?)
        }),
        ("reorder", |on| {
            let change = |path: &str, before: Option<&str>, after: Option<&str>| Change {
                path: path.into(),
                before: before.map(|text| text.into()),
                after: after.map(|text| text.into()),
                permissions: None,
            };
            let changes = [
                change("branches/part.md", Some("Part"), None),
                change("branches/Ep1/One.md", Some("One"), Some("New")),
                change("branches/Ep1/Three.md", None, Some("Part")),
            ];
            on.store.reorder(&on.work, &changes)
        }),
        ("append_decision", |on| {
            let decision = Decision {
                date: "2026-12-10",
                branch: "branches/part.md",
                action: Action::Copy,
            };
            let path = on.work.path().to_owned();
            Ok(on.store.append_decision(&path, &decision)?)
        }),
        ("a record kept", |on| {
            let mut notes = sidecar(&on.work, &on.at("branches/part.md"), BranchRecord::Comments)?;
            notes.save(&mut on.store, &["one"])
        }),
        ("a record taken away", |on| {
            let mut notes = sidecar(&on.work, &on.at("branches/part.md"), BranchRecord::Comments)?;
            Ok(notes.clear(&on.store)?)
        }),
    ];

    #[test]
    fn review_5_nothing_the_store_does_is_a_change_outside_vivarium() -> io::Result<()> {
        for (what, way) in WAYS {
            let mut on = Read::new()?;
            assert!(way(&mut on).is_ok(), "{what}");
            assert!(on.unchanged(), "{what}");
            std::fs::write(on.at("branches/Ep1/Two.md"), "Hers")?;
            assert!(!on.unchanged(), "{what}: another program's is");
        }
        Ok(())
    }

    /// The copy in the cloud or a phone may write a name with its accents together where the disk keeps them apart.
    #[test]
    fn review_5_a_name_asked_for_in_another_unicode_form_is_the_same_file() -> io::Result<()> {
        const PART: &str = "branches/Ni\u{f1}a/Caf\u{e9}.md";
        let ways: [(&str, Way); 5] = [
            ("written", |on| {
                let base = hash(b"Menu");
                on.store
                    .write_inside(&on.work, Path::new(PART), b"New", &base)
            }),
            ("removed", |on| {
                let path = on.at(PART);
                on.store.remove(&path, &hash(b"Menu"))
            }),
            ("moved", |on| {
                let from = format!("work/{PART}");
                Ok(on
                    .store
                    .relocate(&on.space, &from, "work/branches/Caf\u{e9}.md")?)
            }),
            ("one made beside it", |on| {
                let at = Path::new("branches/Ni\u{f1}a/new.md");
                Ok(on.store.create_inside(&on.work, at, b"New", false)?)
            }),
            ("a new one in another form, and written again", |on| {
                let at = Path::new("branches/Ep1/Pe\u{f1}a.md");
                on.store.create_inside(&on.work, at, b"New", false)?;
                let base = hash(b"New");
                let apart = Path::new("branches/Ep1/Pen\u{303}a.md");
                on.store.write_inside(&on.work, apart, b"Newer", &base)
            }),
        ];
        for (what, way) in ways {
            let mut on = Read::with(("branches/Nin\u{303}a/Cafe\u{301}.md", "Menu"))?;
            let done = way(&mut on);
            assert!(done.is_ok(), "{what}: {done:?}");
            assert!(on.unchanged(), "{what}: not another program's change");
        }
        Ok(())
    }

    #[test]
    fn review_5_a_move_does_not_hide_what_another_program_did_to_what_moves() -> io::Result<()> {
        let outside: [(&str, OtherProgram); 4] = [
            ("written and put back", |on| {
                std::fs::write(on.at("branches/Ep1/One.md"), "Theirs")?;
                std::fs::write(on.at("branches/Ep1/One.md"), "One")
            }),
            ("written, the one beside it", |on| {
                std::fs::write(on.at("branches/Ep1/Two.md"), "Theirs")
            }),
            ("made beside it", |on| {
                std::fs::write(on.at("branches/Ep1/Three.md"), "Theirs")
            }),
            ("taken away from beside it", |on| {
                std::fs::remove_file(on.at("branches/Ep1/Two.md"))
            }),
        ];
        for (what, change) in outside {
            let mut on = Read::new()?;
            change(&on)?;
            on.store.relocate(
                &on.space,
                "work/branches/Ep1/One.md",
                "work/branches/ep1/one.md",
            )?;
            assert!(!on.unchanged(), "{what}");
        }
        let mut on = Read::new()?;
        std::fs::remove_file(on.at("branches/part.md"))?;
        on.store.relocate(
            &on.space,
            "work/branches/Ep1/One.md",
            "work/branches/part.md",
        )?;
        assert!(!on.unchanged(), "what was at the new place, taken away");
        Ok(())
    }

    #[test]
    fn review_5_a_look_that_comes_in_the_middle_of_a_change_waits_for_it() -> io::Result<()> {
        let mut on = Read::new()?;
        let looks = Arc::new(Mutex::new(Vec::new()));
        let (check, looking) = (on.check.clone(), looks.clone());
        on_aside_read(Some(Box::new(move |_| {
            let check = check.clone();
            let look = std::thread::spawn(move || check.check(&CancellationToken::new()));
            std::thread::sleep(std::time::Duration::from_millis(50));
            lock(&looking).push(look);
        })));
        let path = on.at("branches/part.md");
        let removed = on.store.remove(&path, &hash(b"Part"));
        on_aside_read(None);
        assert!(removed.is_ok());
        let looks = std::mem::take(&mut *lock(&looks));
        assert_eq!(looks.len(), 1);
        for look in looks {
            look.join()
                .map_err(|_| io::Error::other("the look panicked"))??;
        }
        assert!(on.unchanged());
        Ok(())
    }

    /// The store clears the folders a part leaves empty, and no scan waits for that.
    #[test]
    fn review_5_an_empty_folder_that_goes_while_it_is_looked_at_is_no_change() -> io::Result<()> {
        let on = Read::new()?;
        let empty = on.at("branches/Ep2");
        let stop = CancellationToken::new();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                while !stop.is_cancelled() {
                    let _ = std::fs::create_dir(&empty);
                    let _ = store::remove_empty_dir(&empty);
                }
            });
            let looks = (0..500).all(|_| on.unchanged());
            stop.cancel();
            assert!(looks);
        });
        Ok(())
    }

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
        let aside = work.path().join("aside");
        std::fs::rename(&chapter, &aside)?;
        std::fs::rename(&aside, &chapter)?;
        assert_eq!(std::fs::read(chapter.join("part.md"))?, b"Parte");
        assert!(check.check(&stop).is_err());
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
        check.check(&stop)?;
        std::fs::remove_file(chapter.join(".DS_Store"))?;
        check.check(&stop)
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
        check.check(&stop)
    }

    #[test]
    fn a_look_reads_again_only_what_neither_the_record_nor_the_store_knows() -> io::Result<()> {
        let mut on = Read::new()?;
        let stop = CancellationToken::new();
        let part = on.at("branches/part.md");
        assert!(on.store.write(&part, b"New", &hash(b"Part")).is_ok());
        let look = || reads::under(on.work.path(), || on.check.check(&stop));
        let (seen, read) = look();
        seen?;
        assert_eq!(
            read,
            [],
            "the first look and the write left every file known"
        );
        std::fs::write(on.at("branches/Ep1/One.md"), "Theirs")?;
        let (seen, read) = look();
        assert!(seen.is_err());
        assert_eq!(read, [("branches/Ep1/One.md".to_owned(), 1)]);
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

    // While a run works the author accepts a card (the file as it was is kept, to take it back), a draft is saved, a list of hers grows
    // and the journal gets its entry: none of it is somebody else's change, and a record that is new tomorrow is not either.
    #[test]
    fn review_5_any_record_of_the_work_may_change_through_the_store_and_only_through_it()
    -> io::Result<()> {
        for file in [
            "proposals/undo/a.json",
            "drafts/branches/part-2.md.json",
            "additions/log.json",
            "presence.json",
            "paragraph-proposals.json",
            "map-pins.json",
            "types.json",
            "agent/journal/2026-12-24.md",
            "agent/outcomes.jsonl",
            "one-more.json",
        ] {
            let work = tempfile::tempdir()?;
            let mut store = Store::default();
            let check = store.review_integrity(Directory::open(work.path())?);
            let stop = CancellationToken::new();
            check.check(&stop)?;
            let at = Path::new(".vivarium").join(file);
            store.create_inside(&Directory::open(work.path())?, &at, b"One", true)?;
            assert!(check.check(&stop).is_ok(), "{file}: made");
            let written = store.write(&work.path().join(&at), b"Two", &hash(b"One"));
            assert!(written.is_ok(), "{file}");
            assert!(check.check(&stop).is_ok(), "{file}: changed");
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
        let decision = Decision {
            date: "2026-12-10",
            branch: "draft.md",
            action: Action::Copy,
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
