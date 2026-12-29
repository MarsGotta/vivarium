//! A cycle version uses the same private index, commit and ref publication as automatic versions.
use std::{
    collections::BTreeMap,
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};

use super::{
    Entry, Git, Head, IndexLock, Prepared, SavedFile, Scratch, base_tree, changes_of, commit,
    in_turn, inside, stage_changes, text, tree_of,
};
use crate::payload::CloseStatus;
use crate::store::{
    Directory,
    decisions::{self, CloseAction, CloseEntry, LOG},
};
use serde::Deserialize;
use vivarium_core::{field, is_published, splice_quoted_body, split};

const CLOSE_FOLDER: &str = ".vivarium/close";
const PRE_IMAGES: &str = ".vivarium/proposals/undo";

pub(crate) fn record_close(
    root: &Path,
    work: &Directory,
    subject: &str,
    branch: &str,
    id: &str,
    date: &str,
    paths: &[&Path],
) -> Option<bool> {
    let git = Git::new(root);
    let scope = inside(root, work.path())?;
    if !git.keeps() || !git.idle() || !work.is_current() {
        return None;
    }
    let key = crate::store::hash(id.as_bytes());
    let owner = git.dir().join(format!("vivarium-close-index-{key}"));
    let marker = marker(&key);
    if recover_close(&git, &owner, &marker)? {
        return Some(false);
    }
    let lock = in_turn(|| IndexLock::named(&git, owner.clone()))?;
    let version = CloseVersion {
        paths,
        branch,
        id,
        subject,
        marker: &marker,
        date,
    };
    prepare(&git, work, &scope, version)?.publish(&git, lock, hold_finish, true)?;
    Some(true)
}

fn marker(key: &str) -> String {
    format!("Vivarium-Cycle-Close: {key}")
}

pub(crate) fn close_saved(root: &Path, id: &str) -> bool {
    let git = Git::new(root);
    Head::read(&git)
        .and_then(|head| recorded(&git, &head, &marker(&crate::store::hash(id.as_bytes()))))
        .is_some_and(|version| version.is_some())
}

pub(super) fn branch_has_close(root: &Path, branch: &Path) -> Option<bool> {
    let relative = branch.strip_prefix(root).ok()?;
    if relative.components().count() == 1 {
        return Some(false);
    }
    let work = root.join(relative.components().next()?);
    let work = Directory::open(&work).ok()?;
    let file = crate::store::review::sidecar(&work, branch, "close").ok()?;
    Some(
        file.exists()
            && file.decode::<CloseJournal>().map_or(true, |journal| {
                journal.is_some_and(|journal| !close_saved(root, &journal.id))
            }),
    )
}

#[derive(Deserialize)]
struct CloseJournal {
    id: String,
    #[serde(default)]
    proposals: Vec<JournalProposal>,
    deciding: Option<JournalDecision>,
}

#[derive(Deserialize)]
struct JournalProposal {
    id: String,
    target: String,
    status: CloseStatus,
}

#[derive(Deserialize)]
struct JournalDecision {
    id: String,
    result: Option<String>,
}

impl CloseJournal {
    fn holds(&self, path: &Path) -> bool {
        self.proposals.iter().any(|item| {
            (Path::new(&item.target) == path || is_pre_image_of(path, &item.id))
                && (item.status == CloseStatus::Accepted
                    || self.deciding.as_ref().is_some_and(|decision| {
                        decision.id == item.id && decision.result.is_some()
                    }))
        })
    }
}

/// Whether the path is the pre-image kept to take back the acceptance of a proposal, whatever revision of its id.
fn is_pre_image_of(path: &Path, id: &str) -> bool {
    let base = |name: &str| name.split('~').next().map(str::to_owned);
    path.starts_with(PRE_IMAGES)
        && path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| base(stem) == base(id))
}

fn journals(work: &Directory, folder: &Path, found: &mut Vec<CloseJournal>) -> io::Result<()> {
    let entries = match work.entries(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for (name, directory) in entries {
        let path = folder.join(name);
        if directory {
            journals(work, &path, found)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            found.push(serde_json::from_slice(&work.read(&path)?)?);
        }
    }
    Ok(())
}

fn pending_at(git: &Git, work: &Directory, path: &Path, except: Option<&str>) -> Option<bool> {
    let mut found = Vec::new();
    journals(work, Path::new(CLOSE_FOLDER), &mut found).ok()?;
    for journal in found {
        if Some(journal.id.as_str()) != except
            && journal.holds(path)
            && recorded(
                git,
                &Head::read(git)?,
                &marker(&crate::store::hash(journal.id.as_bytes())),
            )?
            .is_none()
        {
            return Some(true);
        }
    }
    Some(false)
}

/// Whether a close of the work has not reached its named version yet.
fn close_pending(git: &Git, work: &Directory) -> Option<bool> {
    let mut found = Vec::new();
    journals(work, Path::new(CLOSE_FOLDER), &mut found).ok()?;
    for journal in found {
        let marker = marker(&crate::store::hash(journal.id.as_bytes()));
        if recorded(git, &Head::read(git)?, &marker)?.is_none() {
            return Some(true);
        }
    }
    Some(false)
}

/// What the engine writes down by itself (the outcomes and the journal) goes with the named version of the
/// close that is under way, and with the next automatic version when none is.
fn is_engine_record(relative: &Path) -> bool {
    let agent = Path::new(".vivarium/agent");
    relative == agent.join("outcomes.jsonl") || relative.starts_with(agent.join("journal"))
}

/// Close journals belong to named versions. Hold a branch or accepted target while its
/// close is pending, leaving ordinary saves elsewhere in the work eligible.
pub(super) fn automatic_path(root: &Path, git: &Git, path: &str, file: &SavedFile) -> bool {
    let Some((work, relative)) = path.split_once('/') else {
        return true;
    };
    // The author's voice belongs to the space, not to a work: no close holds it back.
    if work == crate::voice::FOLDER && !crate::voice::blocked(root) {
        return true;
    }
    let relative = Path::new(relative);
    if relative.starts_with(CLOSE_FOLDER) {
        return false;
    }
    if is_engine_record(relative) {
        return Directory::open(&root.join(work))
            .ok()
            .and_then(|work| close_pending(git, &work))
            == Some(false);
    }
    if relative.starts_with(PRE_IMAGES) {
        // A close holds back the pre-images of what it accepted, with the files it changed.
        return Directory::open(&root.join(work))
            .ok()
            .and_then(|work| pending_at(git, &work, relative, None))
            == Some(false);
    }
    if relative
        .extension()
        .is_none_or(|extension| extension != "md")
    {
        return true;
    }
    if std::str::from_utf8(&file.bytes)
        .is_ok_and(|source| field(split(source).front, "type").as_deref() == Some("Branch"))
    {
        return branch_has_close(root, &file.path) == Some(false);
    }
    Directory::open(&root.join(work))
        .ok()
        .and_then(|work| pending_at(git, &work, relative, None))
        == Some(false)
}

/// Whether a saved file goes into a version by itself. A connected space's copy must also hear that a tree left: with its folder
/// gone, no close of it can hold that back.
pub(super) fn recorded_by_itself(root: &Path, git: &Git, path: &str, file: &SavedFile) -> bool {
    let left = |work: &str| {
        file.is_removal()
            && crate::store::cloud::settings(root).is_some()
            && fs::symlink_metadata(root.join(work))
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    };
    path.split_once('/').is_some_and(|(work, _)| left(work))
        || automatic_path(root, git, path, file)
}

/// Hold publication until a named version, even before an agent has proposed anything.
pub(super) fn unversioned_publication(root: &Path, file: &SavedFile) -> bool {
    let Ok(source) = std::str::from_utf8(&file.bytes) else {
        return false;
    };
    if field(split(source).front, "type").as_deref() != Some("Branch") || !is_published(source) {
        return false;
    }
    let Ok(relative) = file.path.strip_prefix(root) else {
        return false;
    };
    crate::store::last_saved(root, relative)
        .and_then(|saved| String::from_utf8(saved.bytes).ok())
        .is_none_or(|prior| !is_published(&prior))
}

fn recover_close(git: &Git, owner: &Path, marker: &str) -> Option<bool> {
    let head = Head::read(git)?;
    let saved = recorded(git, &head, marker)?;
    let reached_head = saved
        .as_ref()
        .is_some_and(|id| head.oid.as_ref() == Some(id));
    recover_index(git, owner, reached_head).ok()?;
    Some(saved.is_some())
}

/// Recover only a surviving lock proven to be ours. The work directory is still locked by the
/// caller, so any previous writer of this close has exited before we look at its journal.
pub(super) fn recover_index(git: &Git, owner: &Path, reached_head: bool) -> io::Result<()> {
    let Some(ours) = metadata(owner)? else {
        return Ok(());
    };
    let lock = git.dir().join("index.lock");
    if metadata(&lock)?
        .is_some_and(|actual| (actual.dev(), actual.ino()) == (ours.dev(), ours.ino()))
    {
        if reached_head && ours.len() > 0 {
            fs::rename(lock, git.dir().join("index"))?;
        } else {
            fs::remove_file(lock)?;
        }
    }
    fs::remove_file(owner)
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(Some(meta)),
        Ok(_) => Err(io::Error::other("expected a regular index file")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn recorded(git: &Git, head: &Head, marker: &str) -> Option<Option<String>> {
    let Some(parent) = head.oid.as_deref() else {
        return Some(None);
    };
    let found = git
        .read(
            &[
                "log",
                "-1",
                "--format=%H",
                "--fixed-strings",
                "--grep",
                marker,
                parent,
            ],
            &[],
        )
        .map(text)?;
    Some(super::is_object_id(&found).then_some(found))
}

struct CloseVersion<'a> {
    paths: &'a [&'a Path],
    branch: &'a str,
    id: &'a str,
    subject: &'a str,
    marker: &'a str,
    date: &'a str,
}

fn prepare(
    git: &Git,
    work: &Directory,
    scope: &str,
    version: CloseVersion<'_>,
) -> Option<Prepared> {
    let head = Head::read(git)?;
    let scratch = Scratch::new(git)?;
    let index = scratch.index();
    let mut before = base_tree(git, &index, head.oid.as_deref())?;
    let saved = close_files(git, work, scope, &before, &version)?;
    let files = saved.iter().map(|(path, file)| (path.as_str(), file));
    let changes = changes_of(git, files, &mut before, true)?;
    stage_changes(git, &index, &changes)?;
    let tree = tree_of(git, &index)?;
    let id = commit(
        git,
        &tree,
        head.oid.as_deref(),
        version.subject,
        Some(version.marker),
        Some(version.date),
    )?;
    work.is_current().then_some(Prepared {
        head,
        id,
        changes,
        scratch,
    })
}

fn close_files(
    git: &Git,
    work: &Directory,
    scope: &str,
    before: &BTreeMap<Vec<u8>, Entry>,
    version: &CloseVersion<'_>,
) -> Option<Vec<(String, SavedFile)>> {
    let log = CloseLog::read(work, version.branch)?;
    let mut saved = BTreeMap::new();
    for relative in version.paths.iter().copied() {
        let path = scoped_path(scope, relative)?;
        let bytes = close_bytes(
            git,
            work,
            before.get(path.as_bytes()),
            relative,
            version,
            &log,
        )?;
        saved.insert(path, SavedFile::new(&work.path().join(relative), bytes));
    }
    let log_path = format!("{scope}/{LOG}");
    let prior = blob(git, before.get(log_path.as_bytes()))?;
    let bytes = decisions::version_bytes(&prior, &log.source, |entry| {
        entry.is_some_and(|entry| log.includes(version.branch, entry))
    });
    if bytes != prior {
        saved.insert(log_path, SavedFile::new(&work.path().join(LOG), bytes));
    }
    Some(saved.into_iter().collect())
}

struct CloseLog {
    journal: CloseJournal,
    source: Vec<u8>,
}

impl CloseLog {
    fn read(work: &Directory, branch: &str) -> Option<Self> {
        let sidecar =
            crate::store::review::sidecar(work, &work.path().join(branch), "close").ok()?;
        let journal = sidecar.decode::<CloseJournal>().ok()??;
        let source = read_log(work, &journal).ok()?;
        Some(Self { journal, source })
    }

    fn includes(&self, branch: &str, entry: &CloseEntry) -> bool {
        entry.branch == branch
            && self
                .journal
                .proposals
                .iter()
                .any(|proposal| proposal.id == entry.id())
    }
}

fn close_bytes(
    git: &Git,
    work: &Directory,
    before: Option<&Entry>,
    relative: &Path,
    version: &CloseVersion<'_>,
    log: &CloseLog,
) -> Option<Vec<u8>> {
    if log.journal.holds(relative) && pending_at(git, work, relative, Some(version.id))? {
        let base = blob(git, before)?;
        return replay(base, relative, &log.source, |entry| {
            log.includes(version.branch, entry)
        });
    }
    work.read(relative).ok()
}

fn read_log(work: &Directory, journal: &CloseJournal) -> io::Result<Vec<u8>> {
    match work.read(Path::new(LOG)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && journal.proposals.is_empty() => {
            Ok(Vec::new())
        }
        result => result,
    }
}

pub(super) fn scoped_path(scope: &str, path: &Path) -> Option<String> {
    let path_text = path.to_str()?;
    if path_text.is_empty()
        || !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return None;
    }
    let scoped = format!("{scope}/{path_text}");
    (!super::own_path(scoped.as_bytes())).then_some(scoped)
}

pub(super) fn blob(git: &Git, entry: Option<&Entry>) -> Option<Vec<u8>> {
    entry.map_or_else(
        || Some(Vec::new()),
        |entry| git.read(&["cat-file", "blob", &entry.blob], &[]),
    )
}

/// Reapply only this close's decisions when another close has written the same file.
/// A proposal that depends on unversioned prose cannot be isolated by an exact splice.
fn replay(
    base: Vec<u8>,
    path: &Path,
    log: &[u8],
    belongs: impl Fn(&CloseEntry) -> bool,
) -> Option<Vec<u8>> {
    let mut text = String::from_utf8(base).ok()?;
    let whole_body = field(split(&text).front, "type").as_deref() == Some("State");
    for entry in log
        .split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice::<CloseEntry>(line).ok())
        .filter(belongs)
    {
        if let CloseAction::AcceptClose {
            target,
            quote,
            proposal,
            ..
        } = entry.action
            && Path::new(&target) == path
        {
            text = splice_quoted_body(text, &quote, &proposal, whole_body)?;
        }
    }
    Some(text.into_bytes())
}

#[cfg(debug_assertions)]
fn hold_finish(point: &str) {
    use std::{
        path::PathBuf,
        thread,
        time::{Duration, Instant},
    };

    let Some(path) = std::env::var_os("VIVARIUM_DEBUG_CLOSE_HOLD").map(PathBuf::from) else {
        return;
    };
    if path.file_name().and_then(|name| name.to_str()) != Some(point) {
        return;
    }
    let released = path.with_extension("released");
    if released.exists() || crate::store::signal_publish_hold(&path).is_err() {
        return;
    }
    let deadline = Instant::now() + Duration::from_secs(60);
    while !released.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(not(debug_assertions))]
fn hold_finish(_: &str) {}
