//! What the versions say for the page of the copy: the last changes, the trees that were deleted, what waits to be uploaded and the
//! devices that share the copy.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::ChangeSummary;

use super::questions::shown;
use super::{DEVICES, TRACKED, commit_at, line, merge_base, point, uploads};
use crate::kit::payload::Gender;
use crate::store::device::{DEVICE_ID_LINE, DEVICE_LINE};
use crate::store::git::{Git, Identity, Writing};

/// How many versions the list of changes goes back.
const MOST: &str = "200";
/// The file that makes a folder a tree of the space.
const TREE_MARK: &str = "index.md";

/// What a version did to a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FileChangeKind {
    Added,
    Changed,
    Removed,
}

/// What a change did to a text, in the one thing a list says of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SummaryKind {
    NewParagraphs,
    FewerParagraphs,
    NewSentences,
    FewerSentences,
    Rewritten,
    Data,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
pub struct FileSummary {
    pub what: SummaryKind,
    pub count: u32,
}

impl From<ChangeSummary> for FileSummary {
    fn from(summary: ChangeSummary) -> Self {
        let (what, count) = match summary {
            ChangeSummary::NewParagraphs(count) => (SummaryKind::NewParagraphs, count),
            ChangeSummary::FewerParagraphs(count) => (SummaryKind::FewerParagraphs, count),
            ChangeSummary::NewSentences(count) => (SummaryKind::NewSentences, count),
            ChangeSummary::FewerSentences(count) => (SummaryKind::FewerSentences, count),
            ChangeSummary::Rewritten(count) => (SummaryKind::Rewritten, count),
            ChangeSummary::Data(count) => (SummaryKind::Data, count),
        };
        FileSummary { what, count }
    }
}

/// How many paragraphs of a joined text one device brought.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct FileJoined {
    /// None for this Mac.
    pub device: Option<String>,
    pub count: u32,
}

/// What the tree calls a text, «parte», and how the article before it agrees.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct FileLevel {
    pub noun: String,
    pub gender: Gender,
}

/// One file a version changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FileChange {
    pub path: String,
    pub kind: FileChangeKind,
    /// The title its front matter gives it, as it was after the change (before it, when it went).
    pub title: Option<String>,
    /// The title of the tree it belongs to; none for what belongs to the space.
    pub tree: Option<String>,
    /// Of a text of the tree that has one.
    pub level: Option<FileLevel>,
    /// What changed in a text that was there before and still is.
    pub summary: Option<FileSummary>,
    /// Of a text two devices changed and Vivarium joined: what each brought.
    pub joined: Vec<FileJoined>,
    /// The id of what it held before, when it changed.
    #[serde(skip)]
    #[ts(skip)]
    pub(crate) before: Option<String>,
    /// The id of what the change left, or of what it took when it went.
    #[serde(skip)]
    #[ts(skip)]
    pub(crate) blob: String,
}

/// A version with what it changed.
#[derive(Debug)]
pub(crate) struct Commit {
    pub(crate) id: String,
    pub(crate) at: u32,
    /// The day on this computer's clock, `YYYY-MM-DD`.
    pub(crate) day: String,
    pub(crate) device: Option<String>,
    pub(crate) files: Vec<FileChange>,
}

fn parsed(record: &str) -> Option<Commit> {
    let mut fields = record.split('\0');
    let (id, at, day, device) = (
        fields.next()?,
        fields.next()?,
        fields.next()?,
        fields.next()?,
    );
    let files = changed(fields);
    Some(Commit {
        id: id.to_owned(),
        at: at.parse().ok()?,
        day: day.to_owned(),
        device: device.lines().next().map(str::to_owned),
        files,
    })
}

/// The files a version changed, told as modes, ids and status, then the path, one after another.
fn changed<'a>(mut fields: impl Iterator<Item = &'a str>) -> Vec<FileChange> {
    let mut files = Vec::new();
    while let (Some(told), Some(path)) = (fields.next(), fields.next()) {
        let mut words = told.split(' ').skip(2);
        let (before, after) = (words.next(), words.next());
        let status = words.next();
        let (kind, blob) = match status {
            Some("A") => (FileChangeKind::Added, after),
            Some("D") => (FileChangeKind::Removed, before),
            _ => (FileChangeKind::Changed, after),
        };
        // What Vivarium keeps for itself is no change of hers to read.
        if uploads(path) && !path.split('/').any(|part| part.starts_with('.')) {
            files.push(FileChange {
                path: path.to_owned(),
                kind,
                title: None,
                tree: None,
                level: None,
                summary: None,
                joined: Vec::new(),
                before: before
                    .filter(|_| kind == FileChangeKind::Changed)
                    .map(str::to_owned),
                blob: blob.unwrap_or_default().to_owned(),
            });
        }
    }
    files
}

/// The last versions that changed something of hers, newest first.
pub(crate) fn commits(git: &Git) -> Vec<Commit> {
    let format =
        format!("--format=%x01%H%x00%ct%x00%cd%x00%(trailers:key={DEVICE_LINE},valueonly)");
    let args = [
        "log",
        "-z",
        "-n",
        MOST,
        "--no-merges",
        "--no-renames",
        "--no-show-signature",
        "--date=format-local:%Y-%m-%d",
        "--raw",
        "--no-abbrev",
        &format,
        "HEAD",
    ];
    let told = git.read(&args, &[]).unwrap_or_default();
    String::from_utf8_lossy(&told)
        .split('\u{1}')
        .filter_map(parsed)
        .filter(|commit| !commit.files.is_empty())
        .collect()
}

/// How many joins the list of changes looks back at.
const JOINS: &str = "40";

/// A version that joined what two devices did, with the files both had changed.
#[derive(Debug)]
pub(crate) struct Joining {
    pub(crate) id: String,
    pub(crate) at: u32,
    pub(crate) day: String,
    /// The last version both had, the one of the device that joined and the one it took.
    pub(crate) sides: [String; 3],
    pub(crate) paths: Vec<String>,
}

/// The blob of each file a version holds, by its path.
fn held_at(git: &Git, commit: &str) -> BTreeMap<String, String> {
    let listed = git
        .read(&["ls-tree", "-r", "-z", "--full-tree", commit], &[])
        .unwrap_or_default();
    listed
        .split(|byte| *byte == 0)
        .filter_map(|line| {
            let (meta, path) = std::str::from_utf8(line).ok()?.split_once('\t')?;
            let (_, id) = meta.split_once(" blob ")?;
            Some((path.to_owned(), id.to_owned()))
        })
        .collect()
}

/// The files of hers that both versions hold and say differently. Read from what each holds, which the phone's git tells too.
fn changed_between(git: &Git, from: &str, to: &str) -> BTreeSet<String> {
    let before = held_at(git, from);
    held_at(git, to)
        .into_iter()
        .filter(|(path, id)| before.get(path).is_some_and(|was| was != id))
        .map(|(path, _)| path)
        .filter(|path| uploads(path) && !path.split('/').any(|part| part.starts_with('.')))
        .collect()
}

fn joining(git: &Git, record: &str) -> Option<Joining> {
    let mut fields = record.trim_end().split('\0');
    let (id, at, day, parents) = (
        fields.next()?,
        fields.next()?,
        fields.next()?,
        fields.next()?,
    );
    let (ours, theirs) = parents.split_once(' ')?;
    let base = merge_base(git, ours, theirs)?;
    let mine = changed_between(git, &base, ours);
    let paths: Vec<String> = changed_between(git, &base, theirs)
        .into_iter()
        .filter(|path| path.ends_with(".md") && mine.contains(path))
        .collect();
    (!paths.is_empty()).then(|| Joining {
        id: id.to_owned(),
        at: at.parse().unwrap_or(0),
        day: day.to_owned(),
        sides: [base, ours.to_owned(), theirs.to_owned()],
        paths,
    })
}

/// The last joins where both sides had changed the same text, newest first.
pub(crate) fn joinings(git: &Git) -> Vec<Joining> {
    let args = [
        "log",
        "--merges",
        "-n",
        JOINS,
        "--no-show-signature",
        "--date=format-local:%Y-%m-%d",
        "--format=%x01%H%x00%ct%x00%cd%x00%P",
        "HEAD",
    ];
    let told = git.read(&args, &[]).unwrap_or_default();
    String::from_utf8_lossy(&told)
        .split('\u{1}')
        .filter_map(|record| joining(git, record))
        .collect()
}

/// The text a version holds at `path`.
pub(crate) fn text_at(git: &Git, commit: &str, path: &str) -> Option<String> {
    let bytes = git.read(&["cat-file", "blob", &format!("{commit}:./{path}")], &[])?;
    String::from_utf8(bytes).ok()
}

/// The device a version says made it.
pub(crate) fn device_of(git: &Git, commit: &str) -> Option<String> {
    let format = format!("--format=%(trailers:key={DEVICE_LINE},valueonly)");
    let told = git.read(&["log", "-1", "--no-show-signature", &format, commit], &[])?;
    String::from_utf8_lossy(&told)
        .lines()
        .next()
        .map(shown)
        .filter(|line| !line.is_empty())
}

/// The most a file may weigh to be read for its title.
const TITLED: usize = if cfg!(test) { 32 * 1024 } else { 512 * 1024 };

/// The text of each of these blobs, for those small enough to be read.
pub(crate) fn readable(git: &Git, ids: BTreeSet<String>) -> BTreeMap<String, String> {
    git.small_blobs(ids.into_iter().collect(), TITLED)
        .into_iter()
        .filter_map(|(id, bytes)| Some((id, String::from_utf8(bytes).ok()?)))
        .collect()
}

/// The ids of the files at these paths in a version, by path; those it does not hold are left out.
pub(crate) fn ids_at(git: &Git, commit: &str, paths: &[String]) -> BTreeMap<String, String> {
    if paths.is_empty() {
        return BTreeMap::new();
    }
    let mut args = vec!["ls-tree", "-z", commit, "--"];
    args.extend(paths.iter().map(String::as_str));
    let told = git.read(&args, &[]).unwrap_or_default();
    told.split(|byte| *byte == 0)
        .filter_map(|entry| {
            let (meta, path) = std::str::from_utf8(entry).ok()?.split_once('\t')?;
            let (_, id) = meta.split_once(" blob ")?;
            Some((path.to_owned(), id.to_owned()))
        })
        .collect()
}

/// What a version holds at `path`, and what the one before it held.
pub(crate) fn file_at(git: &Git, commit: &str, path: &str) -> [Option<Vec<u8>>; 2] {
    [format!("{commit}^"), commit.to_owned()]
        .map(|at| git.read(&["cat-file", "blob", &format!("{at}:./{path}")], &[]))
}

/// The trees the history had and the space has no more, each with the last version that held it whole.
pub(crate) fn removed_trees(git: &Git) -> Vec<(String, String, u32)> {
    let args = [
        "-c",
        "core.quotePath=false",
        "log",
        "--no-renames",
        "--diff-filter=D",
        "--name-only",
        "--format=%x01%H %ct",
        "HEAD",
        "--",
        ":(glob)*/index.md",
    ];
    let told = git.read(&args, &[]).unwrap_or_default();
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for record in String::from_utf8_lossy(&told).split('\u{1}') {
        let mut lines = record.lines().filter(|line| !line.is_empty());
        let Some((commit, at)) = lines.next().and_then(|head| head.split_once(' ')) else {
            continue;
        };
        for path in lines {
            let Some(folder) = path.strip_suffix("/index.md") else {
                continue;
            };
            let there = commit_holds(git, "HEAD", path);
            if seen.insert(folder.to_owned()) && !there {
                found.push((
                    folder.to_owned(),
                    format!("{commit}^"),
                    at.parse().unwrap_or(0),
                ));
            }
        }
    }
    found
}

fn commit_holds(git: &Git, commit: &str, path: &str) -> bool {
    git.read(&["cat-file", "-e", &format!("{commit}:./{path}")], &[])
        .is_some()
}

/// The files a version held under a folder, the one that makes it a tree last.
pub(crate) fn tree_files(git: &Git, commit: &str, folder: &str) -> Vec<(String, Vec<u8>)> {
    let listed = git
        .read(&["ls-tree", "-r", "-z", "--full-tree", commit], &[])
        .unwrap_or_default();
    let prefix = format!("{folder}/");
    let mut wanted: Vec<(String, String)> = listed
        .split(|byte| *byte == 0)
        .filter_map(|entry| {
            let (meta, path) = std::str::from_utf8(entry).ok()?.split_once('\t')?;
            let (mode, id) = meta.split_once(" blob ")?;
            let kept = mode != "120000" && path.starts_with(&prefix) && uploads(path);
            kept.then(|| (path.to_owned(), id.to_owned()))
        })
        .collect();
    let mark = format!("{prefix}{TREE_MARK}");
    wanted.sort_by_key(|(path, _)| (*path == mark, path.clone()));
    wanted
        .into_iter()
        .filter_map(|(path, id)| Some((path, git.blobs(vec![id]).pop()?.1)))
        .collect()
}

/// The versions of this device the copy has not taken.
pub(crate) fn waiting(git: &Git, pushed: Option<&str>) -> BTreeSet<String> {
    let mut not = Vec::new();
    for commit in [pushed.map(str::to_owned), commit_at(git, TRACKED)]
        .into_iter()
        .flatten()
    {
        not.push(format!("^{commit}"));
    }
    let mut args = vec!["rev-list", "--no-merges", "HEAD"];
    args.extend(not.iter().map(String::as_str));
    listed(git, &args)
}

/// The versions in `new` that neither `old` nor this device's history holds.
pub(crate) fn brought(git: &Git, old: Option<&str>, new: &str) -> BTreeSet<String> {
    let old = old.map(|old| format!("^{old}"));
    let mut args = vec!["rev-list", "--no-merges", new, "^HEAD"];
    args.extend(old.as_deref());
    listed(git, &args)
}

fn listed(git: &Git, args: &[&str]) -> BTreeSet<String> {
    let told = git.read(args, &[]).unwrap_or_default();
    String::from_utf8_lossy(&told)
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The devices of the copy: each one's id, its name and when it last caught up.
pub(crate) fn devices(git: &Git) -> Vec<(String, String, u32)> {
    let format = "--format=%(refname)%00%(committerdate:unix)%00%(contents:subject)";
    let told = git
        .read(&["for-each-ref", format, DEVICES], &[])
        .unwrap_or_default();
    String::from_utf8_lossy(&told)
        .lines()
        .filter_map(|entry| {
            let mut fields = entry.split('\0');
            let (name, at, subject) = (fields.next()?, fields.next()?, fields.next()?);
            let id = name.strip_prefix(DEVICES)?;
            Some((id.to_owned(), shown(subject), at.parse().ok()?))
        })
        .collect()
}

/// The own mark of the device that made a version, and when it was made.
pub(crate) fn mark_of(git: &Git, commit: &str) -> Option<String> {
    let format = format!("--format=%(trailers:key={DEVICE_ID_LINE},valueonly)");
    let told = git.read(&["log", "-1", &format, commit], &[])?;
    let told = String::from_utf8_lossy(&told);
    let mark = told.lines().next().filter(|mark| !mark.is_empty());
    mark.map(str::to_owned)
}

pub(super) fn made_at(git: &Git, commit: &str) -> u32 {
    let told = git.read(&["log", "-1", "--format=%ct", commit], &[]);
    let told = told.map(|told| String::from_utf8_lossy(&told).trim().to_owned());
    told.and_then(|at| at.parse().ok()).unwrap_or(0)
}

/// Notes that this device caught up now, as a commit of its own after its last one, and says the ref that holds it.
pub(crate) fn stamp(git: &Git, id: &str, name: &str) -> Option<String> {
    let reference = format!("{DEVICES}{id}");
    let empty = git
        .write(
            &["mktree"],
            &[],
            Writing {
                input: Some(b""),
                ..Writing::default()
            },
        )
        .map(line)?;
    let before = commit_at(git, &reference);
    let mut args = vec!["commit-tree", empty.as_str()];
    if let Some(before) = &before {
        args.extend(["-p", before]);
    }
    args.extend(["-m", name]);
    let who = Identity {
        name: "Vivarium".to_owned(),
        email: "vivarium@localhost".to_owned(),
    };
    let writing = Writing {
        identity: Some(&who),
        ..Writing::default()
    };
    let commit = git.write(&args, &[], writing).map(line)?;
    point(git, &reference, &commit)?;
    Some(reference)
}
