//! Reading the space's git history: when a file last changed in a version, and the bytes that version
//! saved. Nothing here writes: git is only asked questions that leave the repository as it was.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use vivarium_core::split;

use super::git::{Git, head_at};
use super::stamps::{FileStamp, file_stamp};
use super::version_names::{BEFORE_BRING_IN, BROUGHT_IN, CYCLE_CLOSED, GONE_BACK};
use crate::base::locks::lock;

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
    root: PathBuf,
    history: Arc<History>,
    /// When the folder's last bring-in was versioned: every file it wrote was written before then.
    pub(crate) brought_in: Option<u32>,
}

/// What was read of the versions of one folder. It is kept: git is asked again only when HEAD points elsewhere, and what
/// she wrote last only when one of the texts asked about is another file too.
struct History {
    /// The version HEAD pointed at; none when it could not be told, and then nothing is kept.
    head: Option<String>,
    /// What the versions that are the author's work, not the ones a bring-in made, changed under the folder,
    /// latest first.
    changes: Vec<Change>,
    brought_in: Option<u32>,
    /// The texts last asked about and what was answered of them.
    written: Mutex<Option<(Vec<Seen>, Written)>>,
}

/// Which of the texts was written last, by its place among them, and when.
type Written = Option<(usize, u32)>;

/// A text as it was when it was asked about.
#[derive(PartialEq, Eq)]
struct Seen {
    path: String,
    changed: u32,
    stamp: Option<FileStamp>,
}

/// The histories read, by the space and the folder.
static KEPT: Mutex<BTreeMap<(PathBuf, String), Arc<History>>> = Mutex::new(BTreeMap::new());

/// How many changes are looked into at a time: the latest ones nearly always say it.
const LOOKED_INTO: usize = 32;

fn seen(texts: &[Text]) -> Vec<Seen> {
    texts
        .iter()
        .map(|text| Seen {
            path: text.path.clone(),
            changed: text.changed,
            stamp: std::fs::metadata(&text.file)
                .ok()
                .map(|meta| file_stamp(&meta)),
        })
        .collect()
}

impl Authorship {
    /// Which of `texts` the author last wrote in, and when: in one of their versions, or since the bring-in
    /// and in no version yet. Changing what a file says of itself, such as the day it is planned for, is
    /// not writing; and a text that is as its version left it was written when that version was made,
    /// whatever time the disk gives its file, which in a copy brought from elsewhere is when it arrived.
    pub(crate) fn last_written(&self, texts: &[Text]) -> Option<(usize, u32)> {
        let asked = seen(texts);
        if let Some((was, answer)) = &*lock(&self.history.written)
            && *was == asked
        {
            return *answer;
        }
        let git = Git::new(&self.root);
        let answer = self
            .in_a_version(&git, texts)?
            .into_iter()
            .chain(self.in_none_yet(&git, texts)?)
            .max_by_key(|&(at, time)| (time, at));
        *lock(&self.history.written) = Some((asked, answer));
        answer
    }

    /// The outer none is that git did not answer, which is kept as nothing.
    fn in_a_version(&self, git: &Git, texts: &[Text]) -> Option<Written> {
        let place: HashMap<&str, usize> = texts
            .iter()
            .enumerate()
            .map(|(at, text)| (text.path.as_str(), at))
            .collect();
        let changes: Vec<(usize, &Change)> = self
            .history
            .changes
            .iter()
            .filter_map(|change| Some((*place.get(change.file.as_str())?, change)))
            .collect();
        for changes in changes.chunks(LOOKED_INTO) {
            let ids = changes
                .iter()
                .flat_map(|(_, change)| [change.before.clone(), change.after.clone()])
                .collect();
            let held: HashMap<String, Vec<u8>> = git.answered_blobs(ids)?.into_iter().collect();
            let found = changes
                .iter()
                .filter(|(_, change)| {
                    let after = held.get(&change.after);
                    after.is_some_and(|after| wrote(held.get(&change.before), after))
                })
                .map(|(at, change)| (*at, change.at))
                .max_by_key(|&(at, time)| (time, at));
            if found.is_some() {
                return Some(found);
            }
        }
        Some(None)
    }

    fn in_none_yet(&self, git: &Git, texts: &[Text]) -> Option<Written> {
        let brought_in = self.brought_in.unwrap_or(0);
        let versioned: HashMap<PathBuf, String> = git.versioned_markdown()?.into_iter().collect();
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
        let held: HashMap<String, Vec<u8>> = git.answered_blobs(ids)?.into_iter().collect();
        Some(
            recent
                .into_iter()
                .filter(|(_, text)| {
                    let before = id(text).and_then(|id| held.get(id));
                    std::fs::read(&text.file).is_ok_and(|now| wrote(before, &now))
                })
                .map(|(at, text)| (at, text.changed))
                .max_by_key(|&(at, time)| (time, at)),
        )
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
    let head = head_at(root);
    let at = (root.to_path_buf(), folder.to_owned());
    let kept = lock(&KEPT).get(&at).cloned();
    let history = match kept.filter(|kept| head.is_some() && kept.head == head) {
        Some(kept) => kept,
        None => {
            let read = Arc::new(history(root, folder, head)?);
            lock(&KEPT).insert(at, Arc::clone(&read));
            read
        }
    };
    Some(Authorship {
        root: root.to_path_buf(),
        brought_in: history.brought_in,
        history,
    })
}

/// What the versions up to `head` changed under `folder`, asked of git.
fn history(root: &Path, folder: &str, head: Option<String>) -> Option<History> {
    let listing = Git::new(root).read(
        &[
            "log",
            "--no-show-signature",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            "-z",
            "--format=%x01%ct%x00%s",
            head.as_deref().unwrap_or("HEAD"),
        ],
        &[folder],
    )?;
    let listing = String::from_utf8_lossy(&listing);
    let mut found = History {
        head,
        changes: Vec::new(),
        brought_in: None,
        written: Mutex::default(),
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
        self.subject.starts_with(CYCLE_CLOSED)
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
        if subject.starts_with(CYCLE_CLOSED) {
            committed.parse().ok()
        } else {
            None
        }
    })
}

/// A file a version removed from the space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Removed {
    /// The file's path from the space's root.
    pub(crate) path: String,
    /// The version that removed it.
    pub(crate) version: String,
    /// The id of what it held before it was removed.
    pub(crate) blob: String,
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
            "--raw",
            "--no-abbrev",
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
        for (path, blob) in removed_paths(changes) {
            if !held.contains(path) && found.iter().all(|seen| seen.path != path) {
                found.push(Removed {
                    path: path.to_owned(),
                    version: version.to_owned(),
                    blob: blob.to_owned(),
                    committed,
                });
            }
        }
    }
    Some(found)
}

/// The paths a version's raw listing says went, each with the id of what it held: the deleted ones, and the old path of
/// a rename that is not a move for the author (see [`removed_under`]).
fn removed_paths(changes: &str) -> Vec<(&str, &str)> {
    let mut tokens = changes.split('\0').map(str::trim_start);
    let mut gone = Vec::new();
    while let Some(said) = tokens.next() {
        // «:100644 000000 before after D», and then the path, or both paths of a rename.
        let mut parts = said.split(' ').skip(2);
        let (Some(held), Some(status)) = (parts.next(), parts.nth(1)) else {
            continue;
        };
        match status.chars().next() {
            Some('D') => gone.extend(
                tokens
                    .next()
                    .filter(|path| !path.is_empty())
                    .map(|path| (path, held)),
            ),
            Some('R' | 'C') => {
                let (Some(old), Some(new)) = (tokens.next(), tokens.next()) else {
                    break;
                };
                let score: u32 = status[1..].parse().unwrap_or(0);
                let name = |path: &str| path.rsplit('/').next().map(str::to_owned);
                if status.starts_with('R') && score < RENAME && name(old) != name(new) {
                    gone.push((old, held));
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
    Git::new(root).read(&["cat-file", "blob", removed.blob.as_str()], &[])
}

/// What each of these files held before its removal, by [`Removed::blob`], asked of git all at once. One whose text git
/// does not give is left out.
pub(crate) fn before_removals<'a>(
    root: &Path,
    removed: impl Iterator<Item = &'a Removed>,
) -> HashMap<String, Vec<u8>> {
    let ids = removed.map(|removed| removed.blob.clone()).collect();
    Git::new(root).blobs(ids).into_iter().collect()
}
