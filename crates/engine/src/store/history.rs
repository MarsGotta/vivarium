//! Reading the space's git history: when a file last changed in a version, and the bytes that version
//! saved. Nothing here writes: git is only asked questions that leave the repository as it was.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use vivarium_core::split;

use super::git::Git;

/// The first words of the message of the version a finished cycle close makes.
const CLOSE_VERSION: &str = "Ciclo cerrado: ";
/// The last words of the message of the version a bring-in makes.
pub(crate) const BROUGHT_IN: &str = " traído a Vivarium";
/// The first words of the message of the version that keeps a folder as it was before a bring-in.
pub(crate) const BEFORE_BRING_IN: &str = "Antes de traer ";
/// The last words of the message of the version that goes back from a bring-in.
pub(crate) const GONE_BACK: &str = " vuelve a como estaba";

/// Whether a version message says Vivarium made the version itself, not the author's work. A cycle close is
/// not one of them: it keeps what the author wrote until then, and Vivarium changes nothing in a text by it.
fn made_by_vivarium(subject: &str) -> bool {
    subject.starts_with(BEFORE_BRING_IN)
        || subject.ends_with(BROUGHT_IN)
        || subject.ends_with(GONE_BACK)
}

/// A file one of the author's versions changed: when the version was made, and what the file held before
/// and after it, by git's names for them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    file: String,
    at: u32,
    before: String,
    after: String,
}

/// A text of a work, to ask when its author last wrote in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Text {
    /// Its path from the space's root, as the versions name it.
    pub(crate) path: String,
    pub(crate) file: PathBuf,
    /// When the file changed, as the disk says it, in seconds since 1970.
    pub(crate) changed: u32,
}

/// What the versions of a folder say about who wrote its files.
pub(crate) struct Authorship {
    git: Git,
    /// What the versions that are the author's work, not the ones a bring-in made, changed under the folder,
    /// latest first.
    changes: Vec<Change>,
    /// When the folder's last bring-in was versioned: every file it wrote was written before then.
    pub(crate) brought_in: Option<u32>,
}

/// How many changes are looked into at a time: the latest ones nearly always say it.
const LOOKED_INTO: usize = 32;

impl Authorship {
    /// Which of `texts` the author last wrote in, and when: in one of their versions, or since the bring-in
    /// and in no version yet. Changing what a file says of itself, such as the day it is planned for, is
    /// not writing; and a text that is as its version left it was written when that version was made,
    /// whatever time the disk gives its file, which in a copy brought from elsewhere is when it arrived.
    pub(crate) fn last_written(&self, texts: &[Text]) -> Option<(usize, u32)> {
        self.in_a_version(texts)
            .into_iter()
            .chain(self.in_none_yet(texts))
            .max_by_key(|&(at, time)| (time, at))
    }

    fn in_a_version(&self, texts: &[Text]) -> Option<(usize, u32)> {
        let place: HashMap<&str, usize> = texts
            .iter()
            .enumerate()
            .map(|(at, text)| (text.path.as_str(), at))
            .collect();
        let changes: Vec<(usize, &Change)> = self
            .changes
            .iter()
            .filter_map(|change| Some((*place.get(change.file.as_str())?, change)))
            .collect();
        changes.chunks(LOOKED_INTO).find_map(|changes| {
            let ids = changes
                .iter()
                .flat_map(|(_, change)| [change.before.clone(), change.after.clone()])
                .collect();
            let held: HashMap<String, Vec<u8>> = self.git.blobs(ids).into_iter().collect();
            changes
                .iter()
                .filter(|(_, change)| {
                    let after = held.get(&change.after);
                    after.is_some_and(|after| wrote(held.get(&change.before), after))
                })
                .map(|(at, change)| (*at, change.at))
                .max_by_key(|&(at, time)| (time, at))
        })
    }

    fn in_none_yet(&self, texts: &[Text]) -> Option<(usize, u32)> {
        let brought_in = self.brought_in.unwrap_or(0);
        let versioned: HashMap<PathBuf, String> = self.git.versioned_markdown().collect();
        let id = |text: &Text| versioned.get(Path::new(&text.path));
        let recent: Vec<(usize, &Text)> = texts
            .iter()
            .enumerate()
            .filter(|(_, text)| text.changed > brought_in)
            .collect();
        let ids = recent
            .iter()
            .filter_map(|(_, text)| id(text).cloned())
            .collect();
        let held: HashMap<String, Vec<u8>> = self.git.blobs(ids).into_iter().collect();
        recent
            .into_iter()
            .filter(|(_, text)| {
                let before = id(text).and_then(|id| held.get(id));
                std::fs::read(&text.file).is_ok_and(|now| wrote(before, &now))
            })
            .map(|(at, text)| (at, text.changed))
            .max_by_key(|&(at, time)| (time, at))
    }
}

/// Whether the text itself changed, and not only what the file says of itself above it.
fn wrote(before: Option<&Vec<u8>>, after: &[u8]) -> bool {
    let body = |bytes: &[u8]| {
        let source = String::from_utf8_lossy(bytes);
        split(&source).body.to_owned()
    };
    before.is_none_or(|before| before != after && body(before) != body(after))
}

/// The authorship of the files under `folder`, read from the space's versions. None when the space
/// is no git repository.
pub(crate) fn authorship(root: &Path, folder: &str) -> Option<Authorship> {
    let git = Git::new(root);
    let listing = git.read(
        &[
            "log",
            "--no-show-signature",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "-z",
            "--format=%x01%ct%x00%s",
        ],
        &[folder],
    )?;
    let listing = String::from_utf8_lossy(&listing);
    let mut found = Authorship {
        git,
        changes: Vec::new(),
        brought_in: None,
    };
    for record in listing.split('\u{1}').skip(1) {
        let mut fields = record.splitn(3, '\0');
        let (Some(committed), Some(subject), Some(files)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let Ok(committed) = committed.parse::<u32>() else {
            continue;
        };
        if subject.ends_with(BROUGHT_IN) {
            found.brought_in = found.brought_in.max(Some(committed));
        }
        if !made_by_vivarium(subject) {
            found.changes.extend(changes(files, committed));
        }
    }
    found.changes.sort_by_key(|change| Reverse(change.at));
    Some(found)
}

/// The files a version changed, from git's raw listing: «:100644 100644 before after M», and the path.
fn changes(files: &str, at: u32) -> impl Iterator<Item = Change> {
    let mut fields = files
        .split('\0')
        .map(str::trim)
        .filter(|field| !field.is_empty());
    std::iter::from_fn(move || {
        let said = fields.next()?;
        let file = fields.next()?.to_owned();
        let mut ids = said.split(' ').skip(2).map(str::to_owned);
        Some(Change {
            file,
            at,
            before: ids.next()?,
            after: ids.next()?,
        })
    })
}

/// The last version of the space that changed a file, and the file as that version saved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Saved {
    /// When the version was made (its committer date), in seconds since 1970.
    pub(crate) committed: u32,
    /// The first line of the version's message.
    pub(crate) subject: String,
    /// The file as the version saved it.
    pub(crate) bytes: Vec<u8>,
}

impl Saved {
    /// Whether the version is a finished cycle close.
    pub(crate) fn is_close(&self) -> bool {
        self.subject.starts_with(CLOSE_VERSION)
    }
}

/// The last version that changed `file`, a path inside the space, and what it saved there. None when
/// the space is no git repository, no version has changed the file, or the last one removed it.
pub(crate) fn last_saved(root: &Path, file: &Path) -> Option<Saved> {
    let git = Git::new(root);
    let relative = file.to_str()?;
    let listing = git.read(
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
        ],
        &[relative],
    )?;
    let listing = String::from_utf8(listing).ok()?;
    let mut fields = listing.trim_end().splitn(3, '\0');
    let version = fields.next().filter(|version| !version.is_empty())?;
    let committed = fields.next()?.parse().ok()?;
    let subject = fields.next()?.to_owned();
    let blob = format!("{version}:./{relative}");
    let bytes = git.read(&["cat-file", "blob", blob.as_str()], &[])?;
    Some(Saved {
        committed,
        subject,
        bytes,
    })
}

/// When the newest finished cycle close that saved something under `folder` was made (its committer date), in
/// seconds since 1970. None when the space is no git repository or no close saved anything there.
pub(crate) fn last_close(root: &Path, folder: &str) -> Option<u32> {
    let listing = Git::new(root).read(
        &["log", "--no-show-signature", "--format=%ct%x00%s"],
        &[folder],
    )?;
    String::from_utf8_lossy(&listing).lines().find_map(|line| {
        let (committed, subject) = line.split_once('\0')?;
        if subject.starts_with(CLOSE_VERSION) {
            committed.parse().ok()
        } else {
            None
        }
    })
}

/// A file a version removed from the space, and the version that removed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Removed {
    /// The file's path from the space's root.
    pub(crate) path: String,
    /// The version that removed it.
    pub(crate) version: String,
    /// When that version was made, in seconds since 1970.
    pub(crate) committed: u32,
}

/// The files under `folder` that a version removed and the newest version does not hold, newest
/// removal first and each path once. A move is not a removal, and a file that a later version brought
/// back is not listed. None when the space is no git repository or git refused.
///
/// Git calls a file moved when another one in the same version holds enough of its bytes. That is a
/// move for the author when the file keeps its name (it went to another folder, whatever was edited
/// in it) or when half of it or more is there under another name (a rename); a file that only shares
/// a smaller part of its bytes with another one that has another name was deleted, and is listed.
pub(crate) fn removed_under(root: &Path, folder: &str) -> Option<Vec<Removed>> {
    let held = Git::new(root).read(&["ls-tree", "-r", "--name-only", "-z", "HEAD"], &[folder])?;
    let held = String::from_utf8_lossy(&held);
    let held: std::collections::HashSet<&str> = held.split('\0').collect();
    let listing = Git::new(root).read(
        &[
            "log",
            "--no-show-signature",
            "-M30%",
            "--name-status",
            "-z",
            "--format=%x01%H%x00%ct",
        ],
        &[folder],
    )?;
    let listing = String::from_utf8_lossy(&listing);
    let mut found: Vec<Removed> = Vec::new();
    for record in listing.split('\u{1}').skip(1) {
        let mut fields = record.splitn(3, '\0');
        let (Some(version), Some(committed), Some(changes)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let Ok(committed) = committed.parse::<u32>() else {
            continue;
        };
        for path in removed_paths(changes) {
            if !held.contains(path) && found.iter().all(|seen| seen.path != path) {
                found.push(Removed {
                    path: path.to_owned(),
                    version: version.to_owned(),
                    committed,
                });
            }
        }
    }
    Some(found)
}

/// The paths a version's `--name-status -z` listing says went: the deleted ones, and the old path of a
/// rename that is not a move for the author (see [`removed_under`]).
fn removed_paths(changes: &str) -> Vec<&str> {
    let mut tokens = changes.split('\0').map(str::trim_start).peekable();
    let mut gone = Vec::new();
    while let Some(status) = tokens.next() {
        match status.chars().next() {
            Some('D') => gone.extend(tokens.next().filter(|path| !path.is_empty())),
            Some('R' | 'C') => {
                let (Some(old), Some(new)) = (tokens.next(), tokens.next()) else {
                    break;
                };
                let score: u32 = status[1..].parse().unwrap_or(0);
                let name = |path: &str| path.rsplit('/').next().map(str::to_owned);
                if status.starts_with('R') && score < RENAME && name(old) != name(new) {
                    gone.push(old);
                }
            }
            Some(_) => {
                tokens.next();
            }
            None => {}
        }
    }
    gone
}

/// How much of a file has to be in another one with another name for that to be the same file renamed.
const RENAME: u32 = 50;

/// The file as the version before its removal saved it.
pub(crate) fn before_removal(root: &Path, removed: &Removed) -> Option<Vec<u8>> {
    let blob = format!("{}^:./{}", removed.version, removed.path);
    Git::new(root).read(&["cat-file", "blob", blob.as_str()], &[])
}
