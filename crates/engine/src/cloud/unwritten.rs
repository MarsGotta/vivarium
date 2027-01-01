//! The files of the version this device holds that its disk does not take: locked, a link in their place, no permission, not
//! down from iCloud. Kept inside `.git`, never in the copy, before the version that needs it: while the disk still has what it
//! had, she has done nothing to it, and no sweep reads it as her change.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::uploads;
use crate::store::Directory;
use crate::store::git::{Git, Writing};

const FOLDER: &str = "vivarium-cloud-unwritten";
/// The note and its copy: one that is damaged leaves the other.
const NOTES: [&str; 2] = ["note.json", "note.bak.json"];

/// What the disk has at a path. Only what is not found is absent: anything else that cannot be read is something of hers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Disk {
    Absent,
    Holds(Vec<u8>),
    Other,
}

impl Disk {
    pub(crate) fn of(space: &Directory, path: &str) -> Disk {
        match space.read(Path::new(path)) {
            Ok(bytes) => Disk::Holds(bytes),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                // A link that leads nowhere is not found when followed, and is there all the same.
                match std::fs::symlink_metadata(space.path().join(path)) {
                    Ok(_) => Disk::Other,
                    Err(_) => Disk::Absent,
                }
            }
            Err(_) => Disk::Other,
        }
    }

    /// Whether it holds what a version says: these bytes, or nothing.
    pub(crate) fn says(&self, version: Option<&Vec<u8>>) -> bool {
        match (self, version) {
            (Disk::Absent, None) => true,
            (Disk::Holds(here), Some(there)) => here == there,
            _ => false,
        }
    }

    /// The bytes it holds, when it holds some.
    pub(crate) fn bytes(&self) -> Option<&Vec<u8>> {
        match self {
            Disk::Holds(bytes) => Some(bytes),
            _ => None,
        }
    }
}

/// What the disk had, as the note keeps it: by git's id, never the bytes, which may be a picture of many megabytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kept {
    Absent,
    Holds(String),
    Other,
}

impl Kept {
    /// What the disk holds now, to compare with what was kept: nothing is written. None when git gives no id for it: that is
    /// neither the same as anything nor something else.
    pub(crate) fn of(git: &Git, disk: &Disk) -> Option<Kept> {
        Kept::told(git, disk, &[])
    }

    /// The same, with the bytes put in git so that they can be read again. None when they are not kept.
    pub(crate) fn keeping(git: &Git, disk: &Disk) -> Option<Kept> {
        Kept::told(git, disk, &["-w"])
    }

    fn told(git: &Git, disk: &Disk, write: &[&str]) -> Option<Kept> {
        match disk {
            Disk::Absent => Some(Kept::Absent),
            Disk::Holds(bytes) => id_of(git, bytes, write).map(Kept::Holds),
            Disk::Other => Some(Kept::Other),
        }
    }

    /// The bytes it names, when it names some.
    pub(crate) fn read(&self, git: &Git) -> Option<Vec<u8>> {
        match self {
            Kept::Holds(id) => git.blobs(vec![id.clone()]).pop().map(|(_, bytes)| bytes),
            _ => None,
        }
    }
}

#[cfg(test)]
thread_local! {
    /// A test's git that cannot hash, as a full disk or no process to spare would leave it.
    pub(crate) static HASH_FAILS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn id_of(git: &Git, bytes: &[u8], write: &[&str]) -> Option<String> {
    #[cfg(test)]
    if HASH_FAILS.get() {
        return None;
    }
    let writing = Writing {
        input: Some(bytes),
        ..Writing::default()
    };
    let args = [&["hash-object", "--no-filters", "--stdin"][..], write].concat();
    let told = git.write(&args, &[], writing)?;
    Some(String::from_utf8_lossy(&told).trim().to_owned())
}

/// A file that waits to be written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Unwritten {
    /// What the disk had when it was not taken.
    pub(crate) was: Kept,
    /// What the version holds: none when it takes the file away.
    pub(crate) version: Option<String>,
}

impl Unwritten {
    /// What to note of a file that was not taken: what the disk has and what the version will hold. None when git does not keep
    /// either: a note without it would say that there is nothing to keep.
    pub(crate) fn noting(git: &Git, disk: &Disk, version: Option<&Vec<u8>>) -> Option<Unwritten> {
        let version = match version {
            Some(bytes) => Some(id_of(git, bytes, &["-w"])?),
            None => None,
        };
        Some(Unwritten {
            was: Kept::keeping(git, disk)?,
            version,
        })
    }

    /// Whether the disk still has what it had when the file was not taken; none when that cannot be told.
    pub(crate) fn still(&self, git: &Git, now: &Disk) -> Option<bool> {
        Some(self.was == Kept::of(git, now)?)
    }

    /// Whether she has done nothing to the file since: what cannot be read says nothing she did.
    pub(crate) fn untouched(&self, git: &Git, now: &Disk) -> Option<bool> {
        if *now == Disk::Other {
            return Some(true);
        }
        self.still(git, now)
    }

    /// Whether the disk holds what the version says; none when that cannot be told.
    pub(crate) fn landed(&self, git: &Git, now: &Disk) -> Option<bool> {
        Some(match (&self.version, Kept::of(git, now)?) {
            (None, Kept::Absent) => true,
            (Some(version), Kept::Holds(here)) => *version == here,
            _ => false,
        })
    }

    /// The bytes the version holds; an error when git has them no more.
    pub(crate) fn version_bytes(&self, git: &Git) -> Option<Option<Vec<u8>>> {
        match &self.version {
            None => Some(None),
            Some(id) => git
                .blobs(vec![id.clone()])
                .pop()
                .map(|(_, bytes)| Some(bytes)),
        }
    }
}

pub(crate) type Waiting = BTreeMap<String, Unwritten>;

fn folder(root: &Path) -> PathBuf {
    root.join(".git").join(FOLDER)
}

/// What waits. When there is a note and neither copy of it can be read, it is the one git holds; and with that gone too, it is
/// made again from the history. An error only when git cannot say either.
pub(crate) fn unwritten(root: &Path) -> io::Result<Waiting> {
    let folder = folder(root);
    let mut damaged = None;
    for name in NOTES {
        match std::fs::read(folder.join(name)) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(found) => return Ok(found),
                Err(error) => damaged = Some(io::Error::other(error)),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => damaged = Some(error),
        }
    }
    let Some(damaged) = damaged else {
        return Ok(Waiting::new());
    };
    let found = held(root).or_else(|| made_again(root)).ok_or(damaged)?;
    save_unwritten(root, &found)?;
    Ok(found)
}

/// The note as git holds it, beside what it names.
fn held(root: &Path) -> Option<Waiting> {
    let told = Git::new(root).read(&["cat-file", "blob", &format!("{HELD}:note")], &[])?;
    serde_json::from_slice(&told).ok()
}

/// The note, from what the history says: a file the version holds that the folder does not have, or has as it was before, is
/// one that was not taken. What she wrote herself is in no earlier version, and is read as hers.
fn made_again(root: &Path) -> Option<Waiting> {
    let git = Git::new(root);
    let space = Directory::open(root).ok()?;
    let earlier = earlier_versions(&git)?;
    let listed = git.read(&["ls-tree", "-r", "-z", "--full-tree", "HEAD"], &[])?;
    let mut waiting = Waiting::new();
    for (meta, path) in listed.split(|byte| *byte == 0).filter_map(entry) {
        let held = meta.split_whitespace().nth(2)?;
        if !uploads(path) {
            continue;
        }
        let was = Kept::keeping(&git, &Disk::of(&space, path))?;
        if not_taken(&was, (path, held), &earlier) {
            let version = Some(held.to_owned());
            waiting.insert(path.to_owned(), Unwritten { was, version });
        }
    }
    Some(waiting)
}

/// Whether the folder has at `path` what was never written over: nothing, or something it cannot read, or what was there
/// before the version that holds `held`.
fn not_taken(was: &Kept, (path, held): (&str, &str), earlier: &BTreeSet<(String, String)>) -> bool {
    match was {
        Kept::Holds(id) => id != held && earlier.contains(&(path.to_owned(), id.clone())),
        Kept::Absent | Kept::Other => true,
    }
}

fn entry(line: &[u8]) -> Option<(&str, &str)> {
    std::str::from_utf8(line).ok()?.split_once('\t')
}

/// Every content each path has had in the history of this device.
fn earlier_versions(git: &Git) -> Option<BTreeSet<(String, String)>> {
    let args = [
        "log",
        "-m",
        "--raw",
        "-z",
        "--no-abbrev",
        "--no-renames",
        "--no-show-signature",
        "--format=",
        "HEAD",
    ];
    let told = git.read(&args, &[])?;
    let mut fields = told.split(|byte| *byte == 0);
    let mut found = BTreeSet::new();
    while let Some(field) = fields.next() {
        let meta = std::str::from_utf8(field).ok()?.trim_start_matches('\n');
        if let Some(meta) = meta.strip_prefix(':') {
            let path = std::str::from_utf8(fields.next()?).ok()?;
            for id in meta.split_whitespace().skip(2).take(2) {
                found.insert((path.to_owned(), id.to_owned()));
            }
        }
    }
    Some(found)
}

pub(crate) fn save_unwritten(root: &Path, waiting: &Waiting) -> io::Result<()> {
    let folder = folder(root);
    if waiting.is_empty() {
        let _ = Git::new(root).write(&["update-ref", "-d", HELD], &[], Writing::default());
        return match std::fs::remove_dir_all(folder) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(&folder)?;
    let told = serde_json::to_vec(waiting)?;
    hold(&Git::new(root), waiting, &told);
    for name in NOTES {
        let mut file = tempfile::NamedTempFile::new_in(&folder)?;
        io::Write::write_all(&mut file, &told)?;
        file.persist(folder.join(name))
            .map_err(|error| error.error)?;
    }
    Ok(())
}

/// The ref that keeps what the note names from git's own cleaning, which may come before the next turn: what she had is not
/// always in a version. It is never pushed.
const HELD: &str = "refs/vivarium/unwritten";

fn hold(git: &Git, waiting: &Waiting, told: &[u8]) {
    let ids = waiting.values().flat_map(|waits| {
        let was = match &waits.was {
            Kept::Holds(id) => Some(id),
            _ => None,
        };
        was.into_iter().chain(&waits.version)
    });
    let mut listed: String = ids
        .enumerate()
        .map(|(at, id)| format!("100644 blob {id}\t{at}\n"))
        .collect();
    if let Some(note) = id_of(git, told, &["-w"]) {
        listed.push_str(&format!("100644 blob {note}\tnote\n"));
    }
    let writing = Writing {
        input: Some(listed.as_bytes()),
        ..Writing::default()
    };
    if let Some(tree) = git.write(&["mktree"], &[], writing) {
        let tree = String::from_utf8_lossy(&tree).trim().to_owned();
        let _ = git.write(&["update-ref", HELD, &tree], &[], Writing::default());
    }
}
