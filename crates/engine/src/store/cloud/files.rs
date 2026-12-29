//! What goes to the copy, and putting into versions whatever of it no version holds yet: a picture dropped beside a text, the
//! files a tree leaves when it goes to the Trash. What stays on the device is told by its path and its size, nothing else.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::normalize_name;

use super::super::git::{Git, Writing};
use super::super::{Directory, EntryKind, SavedFile, record_batch};
use super::MAX_UPLOAD;
use super::free::holds;
use super::unwritten::{Disk, unwritten};
use crate::sync::left_its_place;

/// The folders of a space Vivarium does not use.
const UNUSED: [&str; 2] = ["redes", "marca"];
/// What Vivarium keeps under `.vivarium/` for one device only: the index and what can be made again, and what is half done.
const DEVICE_ONLY: [&str; 7] = [
    // What was taken out waits here for «Deshacer», on the device it was taken out on.
    "removed",
    "cache",
    "tmp",
    "phone",
    "migration",
    "comment-decisions",
    "space",
];

/// Whether the file at `path`, inside the space, goes to the copy. Its size is asked apart.
pub(crate) fn uploads(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    if path.starts_with('/') || parts.iter().any(|part| part.is_empty()) {
        return false;
    }
    if parts.first().is_some_and(|first| named(&UNUSED, first)) {
        return false;
    }
    let hidden = parts
        .iter()
        .position(|part| part.starts_with('.') && *part != ".vivarium");
    if hidden.is_some() {
        return false;
    }
    match parts.iter().position(|part| *part == ".vivarium") {
        Some(at) => parts.get(at + 1).is_some_and(|next| {
            let next = normalize_name(next);
            !named(&DEVICE_ONLY, &next)
                && !next.starts_with("index.sqlite")
                && !next.ends_with(".lock")
        }),
        None => true,
    }
}

/// Whether `part` is one of these names, however it is spelled: the volume takes `Phone` for `phone`.
fn named(names: &[&str], part: &str) -> bool {
    let part = normalize_name(part);
    names.iter().any(|name| *name == part)
}

/// Why a file of hers does not go to the copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloudLeftWhy {
    /// It weighs more than the copy takes.
    TooBig,
    /// Its name holds something git cannot be told.
    Name,
    /// It is a link to somewhere else, and only what is in the folder goes.
    Link,
    /// It cannot be read.
    Unread,
    /// It is under more folders than are looked into.
    Deep,
    /// Its name or the way to it is longer than this device's disk takes: it is in the copy and not in the folder.
    TooLong,
    /// The copy brought something new for it that the folder does not take: it is in the copy, and the folder keeps what it had.
    Unwritten,
}

/// A file that stays on this device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct LeftOut {
    pub(crate) path: String,
    pub(crate) bytes: u64,
    pub(crate) why: CloudLeftWhy,
}

/// What the files of the space were the last time they were looked at, so that one is read again only when it changed.
#[derive(Debug, Default)]
pub(crate) struct Sweep {
    seen: BTreeMap<String, (u64, u128, String)>,
    pub(crate) left_out: Vec<LeftOut>,
}

struct Seen {
    /// Under more folders than are looked into: it stays unless a version holds it already.
    deep: bool,
    path: String,
    bytes: u64,
    changed: u128,
}

/// What a walk of the space finds: the files that could go, and those that cannot.
#[derive(Default)]
struct Walked {
    files: Vec<Seen>,
    left_out: Vec<LeftOut>,
}

impl Walked {
    fn leave(&mut self, path: &str, bytes: u64, why: CloudLeftWhy) {
        self.left_out.push(LeftOut {
            path: path.to_owned(),
            bytes,
            why,
        });
    }
}

/// The longest path git can be asked about by itself.
const GIT_TAKES: usize = 1020;

/// The most folders a file may be under.
const DEEPEST: usize = 32;

/// Looks at every folder that can hold something, however far down: a link is never followed, so it ends.
fn walk(space: &Directory, found: &mut Walked) -> io::Result<()> {
    let mut folders = vec![(PathBuf::new(), 0_usize)];
    while let Some((folder, depth)) = folders.pop() {
        for (name, kind) in space.listing(&folder)? {
            let path = folder.join(&name);
            let Some(text) = path.to_str() else { continue };
            if !matches!(kind, EntryKind::Directory) {
                meet(space, &path, kind, depth > DEEPEST, found);
            } else if name.to_str().is_some_and(|name| enters(text, name)) {
                folders.push((path, depth + 1));
            }
        }
    }
    Ok(())
}

/// Takes what is no folder: a file that may go, or a link that cannot.
fn meet(space: &Directory, path: &Path, kind: EntryKind, deep: bool, found: &mut Walked) {
    let Some(text) = path.to_str().filter(|text| uploads(text)) else {
        return;
    };
    if !holds(text) {
        found.leave(text, 0, CloudLeftWhy::TooLong);
        // Hers all the same: it goes into her versions and up, while git can be told it.
        if text.len() > GIT_TAKES {
            return;
        }
    }
    match kind {
        EntryKind::File => look(space, path, text, deep, found),
        EntryKind::Other => found.leave(text, 0, CloudLeftWhy::Link),
        EntryKind::Directory => {}
    }
}

/// Whether a folder can hold anything that goes to the copy.
fn enters(path: &str, name: &str) -> bool {
    name == ".vivarium" || uploads(path)
}

fn look(space: &Directory, path: &Path, text: &str, deep: bool, found: &mut Walked) {
    let Ok(meta) = space.open_regular(path).and_then(|file| file.metadata()) else {
        found.leave(text, 0, CloudLeftWhy::Unread);
        return;
    };
    let changed = meta
        .modified()
        .ok()
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    found.files.push(Seen {
        deep,
        path: text.to_owned(),
        bytes: meta.len(),
        changed,
    });
}

/// Whether git cannot be told a file by this name, one to a line.
fn unsayable(path: &str) -> bool {
    path.contains(['\n', '\r'])
}

fn read(space: &Directory, path: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    space
        .open_regular(Path::new(path))
        .ok()?
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

/// The files the version the space is at holds, with git's id of each.
fn recorded(git: &Git) -> BTreeMap<String, String> {
    let listed = git
        .read(&["ls-tree", "-r", "-z", "--full-tree", "HEAD"], &[])
        .unwrap_or_default();
    listed
        .split(|byte| *byte == 0)
        .filter_map(|line| {
            let (meta, path) = std::str::from_utf8(line).ok()?.split_once('\t')?;
            let (mode, id) = meta.split_once(" blob ")?;
            (mode != "120000").then(|| (path.to_owned(), id.to_owned()))
        })
        .collect()
}

/// Git's id of each of these files, asked at once.
fn ids(git: &Git, paths: &[&str]) -> Option<Vec<String>> {
    if paths.is_empty() {
        return Some(Vec::new());
    }
    // «./» so that a name that starts with a quote is read as it is.
    let input: String = paths.iter().map(|path| format!("./{path}\n")).collect();
    let writing = Writing {
        input: Some(input.as_bytes()),
        ..Writing::default()
    };
    let told = git.write(
        &["hash-object", "--no-filters", "--stdin-paths"],
        &[],
        writing,
    )?;
    let ids: Vec<String> = String::from_utf8_lossy(&told)
        .lines()
        .map(str::to_owned)
        .collect();
    (ids.len() == paths.len()).then_some(ids)
}

impl Sweep {
    /// Reads anew the files that changed since the last look.
    fn hash_changed(&mut self, git: &Git, found: &[Seen]) -> Option<()> {
        let stale: Vec<&Seen> = found
            .iter()
            .filter(|file| {
                let known = self.seen.get(&file.path);
                !unsayable(&file.path)
                    && known.is_none_or(|known| (known.0, known.1) != (file.bytes, file.changed))
            })
            .collect();
        let paths: Vec<&str> = stale.iter().map(|file| file.path.as_str()).collect();
        for (file, id) in stale.iter().zip(ids(git, &paths)?) {
            self.seen
                .insert(file.path.clone(), (file.bytes, file.changed, id));
        }
        Some(())
    }
}

/// Why a file that fits stays all the same, unless a version already holds it.
fn kept_back(file: &Seen, held: &BTreeMap<String, String>) -> Option<CloudLeftWhy> {
    if held.contains_key(&file.path) {
        return None;
    }
    let why = if unsayable(&file.path) {
        CloudLeftWhy::Name
    } else {
        CloudLeftWhy::Deep
    };
    (unsayable(&file.path) || file.deep).then_some(why)
}

/// What stays on this device: the files too big to go, and those that cannot be told to git or are too far down.
fn left_behind(
    found: Walked,
    held: &BTreeMap<String, String>,
) -> (Vec<Seen>, Vec<Seen>, Vec<LeftOut>) {
    let (big, fits): (Vec<Seen>, Vec<Seen>) = found
        .files
        .into_iter()
        .partition(|file| file.bytes > MAX_UPLOAD);
    let mut left_out = found.left_out;
    let stays = |file: &Seen, why| LeftOut {
        path: file.path.clone(),
        bytes: file.bytes,
        why,
    };
    left_out.extend(big.iter().map(|file| stays(file, CloudLeftWhy::TooBig)));
    let (kept, small): (Vec<Seen>, Vec<Seen>) = fits
        .into_iter()
        .partition(|file| kept_back(file, held).is_some());
    left_out.extend(
        kept.iter()
            .filter_map(|file| Some(stays(file, kept_back(file, held)?))),
    );
    (small, big, left_out)
}

/// The file at the root of a space.
pub(crate) const SPACE_MARK: &str = "vivarium.yml";

/// Whether the folder is still the space: it can be read, and its own file is in it. A folder that was emptied, or that cannot be
/// reached, is not a space where everything was deleted.
pub(crate) fn is_space(root: &Path) -> bool {
    Directory::open(root)
        .and_then(|space| {
            space.entries(Path::new(""))?;
            space.open_regular(Path::new(SPACE_MARK))
        })
        .is_ok()
}

/// Puts into one version whatever goes to the copy and no version holds: what is new or changed, and what is not there any more.
/// None when it could not be looked at or recorded.
pub(crate) fn sweep(root: &Path, sweep: &mut Sweep) -> Option<()> {
    let space = Directory::open(root).ok()?;
    let git = Git::new(root);
    let waiting = unwritten(root).ok()?;
    let mut found = Walked::default();
    walk(&space, &mut found).ok()?;
    let held = recorded(&git);
    let (small, big, left_out) = left_behind(found, &held);
    sweep.left_out = left_out;
    sweep.left_out.extend(waiting.keys().map(|path| LeftOut {
        path: path.clone(),
        bytes: 0,
        why: CloudLeftWhy::Unwritten,
    }));
    only_in_the_copy(&held, &mut sweep.left_out);
    sweep.hash_changed(&git, &small)?;
    let mut files = changed_files(root, &space, sweep, &held, &small);
    files.extend(removed_files(root, &space, &held, (&small, &big)));
    // What this device could not write holds what it had: that is no change of hers.
    // Where that cannot be told, nothing is recorded: it is looked at again.
    let mut kept = Vec::new();
    for (path, waits) in &waiting {
        if waits.untouched(&git, &Disk::of(&space, path))? {
            kept.push(root.join(path));
        }
    }
    files.retain(|file| !kept.contains(&file.path));
    (record_batch(root, &files, true).0 != super::super::Outcome::Failed).then_some(())
}

/// Says which files of the versions not every device writes, beside what else stays out.
fn only_in_the_copy(held: &BTreeMap<String, String>, left_out: &mut Vec<LeftOut>) {
    let listed: BTreeSet<String> = left_out.iter().map(|left| left.path.clone()).collect();
    let too_long = held
        .keys()
        .filter(|path| uploads(path) && !holds(path) && !listed.contains(*path));
    left_out.extend(too_long.map(|path| LeftOut {
        path: path.clone(),
        bytes: 0,
        why: CloudLeftWhy::TooLong,
    }));
}

fn changed_files(
    root: &Path,
    space: &Directory,
    sweep: &Sweep,
    held: &BTreeMap<String, String>,
    found: &[Seen],
) -> Vec<SavedFile> {
    found
        .iter()
        .filter(|file| sweep.seen.get(&file.path).map(|seen| &seen.2) != held.get(&file.path))
        .filter_map(|file| {
            Some(SavedFile::new(
                &root.join(&file.path),
                read(space, &file.path)?,
            ))
        })
        .collect()
}

fn removed_files(
    root: &Path,
    space: &Directory,
    held: &BTreeMap<String, String>,
    (small, big): (&[Seen], &[Seen]),
) -> Vec<SavedFile> {
    let there: BTreeMap<String, ()> = small
        .iter()
        .chain(big)
        .map(|file| (file.path.clone(), ()))
        .collect();
    held.keys()
        // A name written another way, in its case or its accents, left its old spelling.
        .filter(|path| {
            uploads(path)
                // No device takes for deleted a file that not every one of them writes.
                && holds(path)
                && !there.contains_key(*path)
                && left_its_place(space, &there, path)
        })
        .map(|path| SavedFile::removed(&root.join(PathBuf::from(path))))
        .collect()
}
