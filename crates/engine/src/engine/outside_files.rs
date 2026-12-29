//! Watches every text of the open work for what other programs do to it, keeps versions of it, follows a text that changed place, and
//! tells the app once. The open part is reloaded by its own watcher, which does not wait.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::{Duration, SystemTime};

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{ChangedPassage, PieceKind, RootHeader, changed_passages, split};

use super::outside::OUTSIDE;
use super::phone_sync::landing;
use super::{Engine, EngineEvent, State, lock, record_when_due};
use crate::ai::Now;
use crate::continuity::{self, place_in};
use crate::decisions::PlaceKind;
use crate::error::EngineError;
use crate::index::HealthFinding;
pub(super) use crate::outside_files::Watched;
use crate::outside_files::{OutsideFile, OutsideNotice, Turned};
use crate::payload::TreeEdit;
use crate::roots;
use crate::store::{self, Directory, Moment, Texts};
use crate::tree;
use crate::trouble_log::{Level, Line, note};

/// How often the folder is looked at.
const LOOK: Duration = Duration::from_secs(1);
/// How long after the author last typed her changes are told: never while she writes.
const WRITING: Duration = Duration::from_secs(3);
/// What a file that only says where another one is has in its header.
pub(super) const POINTS_ELSEWHERE: &str = "superseded_by";

/// Some words in a row that stay, go or come together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct OutsidePiece {
    /// What became of them.
    pub kind: OutsidePieceKind,
    /// The words.
    pub text: String,
}

/// What became of some words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum OutsidePieceKind {
    /// They stay.
    Same,
    /// They are gone.
    Removed,
    /// They are new.
    Added,
}

/// A field or a paragraph that another program changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct OutsidePassage {
    /// What the field is called; none for a paragraph.
    pub label: Option<String>,
    /// Its words, in order.
    pub pieces: Vec<OutsidePiece>,
}

/// The work somebody watches, with what stands in its place in the space.
struct Work {
    space: Directory,
    work: Directory,
    work_id: String,
    fresh: bool,
}

/// Starts the thread that watches the texts of whatever work is open.
pub(super) fn start(
    state: &Arc<Mutex<State>>,
    recording: &Arc<Mutex<()>>,
    events: &Sender<EngineEvent>,
    now: &Now,
) -> std::io::Result<()> {
    let (state, recording) = (Arc::downgrade(state), Arc::clone(recording));
    let (events, now) = (events.clone(), Arc::clone(now));
    thread::Builder::new()
        .name("vivarium-texts".to_owned())
        .spawn(move || watch(&state, &recording, &events, &now))?;
    Ok(())
}

fn watch(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &Now,
) {
    loop {
        thread::sleep(LOOK);
        let Some(state) = state.upgrade() else { return };
        let Some(work) = lock(&state).watched_work() else {
            continue;
        };
        let turned = look(&state, &work);
        if turned.is_empty() {
            continue;
        }
        let count = u32::try_from(turned.len()).unwrap_or(u32::MAX);
        let line = Line::new("files", "changed-outside").id("work", &work.work_id);
        note(Level::Info, line.num("files", count));
        let notice = settle(&state, (recording, events), now, &work, turned);
        if notice.is_some_and(|notice| events.send(EngineEvent::OutsideFiles(notice)).is_err()) {
            return;
        }
    }
}

/// Looks at the folder, without holding the engine while it does, and says what is ready to be told.
fn look(state: &Mutex<State>, work: &Work) -> Vec<Turned> {
    let now = store::texts_now(&work.work);
    let first = work
        .fresh
        .then(|| store::texts_in_versions(work.space.path(), &work.work_id));
    lock(state).outside_files(&work.work_id, &now, first)
}

/// Keeps what other programs left in a version, follows what has another place, and says it.
fn settle(
    state: &Mutex<State>,
    (recording, events): (&Mutex<()>, &Sender<EngineEvent>),
    now: &Now,
    work: &Work,
    turned: Vec<Turned>,
) -> Option<OutsideNotice> {
    // What Vivarium saved goes first into a version of its own: it is what the texts said before.
    record_when_due(state, recording, events, Moment::Now);
    let kept = keep_together(state, recording, events, now, work, &turned);
    let mut state = lock(state);
    for renamed in &turned {
        state.follow(work, renamed);
    }
    let files = told(&work.work, &mut state, turned);
    (!files.is_empty()).then(|| OutsideNotice {
        work_id: work.work_id.clone(),
        at: last_change(&work.work, &files),
        kept,
        files,
    })
}

/// Puts what the texts say now into one version. Whether the space keeps versions, so that one has what they said before.
fn keep_together(
    state: &Mutex<State>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &Now,
    work: &Work,
    turned: &[Turned],
) -> bool {
    let _one_at_a_time = lock(recording);
    let keeps = lock(state).store.keeps_versions(work.space.path());
    let Some(_files) = keeps
        .then(|| store::review::lock_at(&work.work).ok())
        .flatten()
    else {
        return keeps;
    };
    let mut files: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    for one in turned.iter().filter(|one| !has_its_version(work, one)) {
        files.extend(one.was.clone().map(|was| (was, None)));
        files.push((one.path.clone(), one.after.clone()));
    }
    let record = |files: &[_], subject| {
        store::record_together(work.space.path(), &work.work, files, subject, &now()).is_some()
    };
    let theirs = record(&files, OUTSIDE);
    // What Vivarium did since is what the last version says.
    let since = record(&as_they_are(&work.work, turned), store::AUTOMATIC);
    if theirs || since {
        let _ = events.send(EngineEvent::VersionsChanged);
    }
    keeps
}

/// Whether what another program left in a text that Vivarium changed since is in a version already, or was nothing to keep.
fn has_its_version(work: &Work, one: &Turned) -> bool {
    let Some(theirs) = &one.after else {
        return one.overtaken;
    };
    let place = format!("{}/{}", work.work_id, one.path.display());
    one.overtaken
        && store::text_known(work.space.path(), "HEAD", &[&place], &store::hash(theirs)).is_some()
}

/// What the texts that Vivarium changed since hold now, or none for the ones it removed.
fn as_they_are(work: &Directory, turned: &[Turned]) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    turned
        .iter()
        .filter(|one| one.overtaken)
        .flat_map(|one| one.was.iter().chain([&one.path]))
        .filter_map(|path| {
            let there = store::text_stamp(&work.path().join(path)).is_some();
            let bytes = work.read(path).ok();
            // One that is there and cannot be read now says nothing.
            (bytes.is_some() == there).then(|| (path.clone(), bytes))
        })
        .collect()
}

/// When the last of the texts changed, in seconds since 1970.
fn last_change(work: &Directory, files: &[OutsideFile]) -> u32 {
    let changed = files
        .iter()
        .filter_map(|file| store::text_stamp(&work.path().join(&file.id)))
        .map(store::TextStamp::seconds)
        .max();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    changed
        .and_then(|seconds| u32::try_from(seconds).ok())
        .unwrap_or_else(|| u32::try_from(now).unwrap_or(u32::MAX))
}

/// The changes as the app tells them, leaving out the files that are no text of the author's: what a folder says of itself, and the
/// ones that only say where another is. Neither is one that Vivarium removed or made again since: there is nothing of it to look at.
fn told(work: &Directory, state: &mut State, turned: Vec<Turned>) -> Vec<OutsideFile> {
    let Some(watched) = &mut state.outside else {
        return Vec::new();
    };
    let mut files = Vec::new();
    let undone = |one: &Turned| {
        let there = store::text_stamp(&work.path().join(&one.path)).is_some();
        one.overtaken && there != one.after.is_some()
    };
    for one in turned.into_iter().filter(|one| !undone(one)) {
        let text = one.after.as_ref().or(one.before.as_ref());
        let source = String::from_utf8_lossy(text.map_or(&[][..], Vec::as_slice)).into_owned();
        let header = RootHeader::read(split(&source).front);
        let points = header
            .as_ref()
            .is_some_and(|header| header.text(POINTS_ELSEWHERE).is_some());
        let named = |path: &Path| path.file_name().is_some_and(|name| name == "index.md");
        let Some(id) = one.path.to_str().filter(|_| !points && !named(&one.path)) else {
            continue;
        };
        files.push(OutsideFile {
            id: id.to_owned(),
            was: one
                .was
                .as_ref()
                .and_then(|was| was.to_str())
                .map(str::to_owned),
            place: place_in(id),
            name: name_of(work, id, &source),
            type_id: header
                .as_ref()
                .and_then(|header| header.text("type"))
                .map(str::to_owned),
            change: one.kind,
        });
        watched.tell(&one);
    }
    files
}

pub(super) fn name_of(work: &Directory, id: &str, source: &str) -> String {
    let nodes = tree::scan_package(work, None);
    nodes.iter().position(|node| node.id == id).map_or_else(
        || continuity::title_of(source, split(source).body, Path::new(id)),
        |at| tree::short_label(&nodes, at),
    )
}

impl State {
    fn watched_work(&self) -> Option<Work> {
        let watched = self.outside.as_ref()?;
        let space = Directory::open(self.root().ok()?).ok()?;
        watched.work.is_current().then(|| Work {
            space,
            work: watched.work.clone(),
            work_id: watched.work_id.clone(),
            fresh: watched.is_new(),
        })
    }

    /// Takes in a look at the folder of `work_id`, and what Vivarium did meanwhile. `first` is what the last version has of it, at the
    /// first look.
    fn outside_files(
        &mut self,
        work_id: &str,
        now: &Texts,
        first: Option<Option<BTreeMap<PathBuf, Vec<u8>>>>,
    ) -> Vec<Turned> {
        let done = self.store.own_since();
        let writing = self.store.typed_within(WRITING);
        let Self { outside, store, .. } = self;
        let Some(watched) = outside
            .as_mut()
            .filter(|watched| watched.work_id == work_id)
        else {
            return Vec::new();
        };
        // What Vivarium wrote since the folder was looked at makes that look old: the next one compares.
        let old = !done.is_empty();
        watched.did(done);
        if !old {
            if let Some(kept) = first.filter(|_| watched.is_new()) {
                watched.begin(kept, |path, bytes| store.wrote_these(path, bytes));
            }
            watched.compare(now);
        }
        watched.settled(writing)
    }

    /// Has what named a text by the place it left find it at the one it has now.
    fn follow(&mut self, work: &Work, renamed: &Turned) {
        let (Some(was), Some(is)) = (
            renamed.was.as_ref().and_then(|was| was.to_str()),
            renamed.path.to_str(),
        ) else {
            return;
        };
        match place_in(is) {
            PlaceKind::Branch => {
                let whole = |id: &str| format!("{}/{id}", work.work_id);
                landing::follow_part(self, &work.space, &whole(was), &whole(is));
            }
            PlaceKind::Root => self.point_to_root(&work.work, renamed, (was, is)),
            _ => {}
        }
    }

    /// Leaves at a root's old place the file that says where it is, as a move inside the app does, when a text still names it so.
    fn point_to_root(&mut self, work: &Directory, renamed: &Turned, (was, is): (&str, &str)) {
        let named = self
            .outside
            .as_ref()
            .is_some_and(|watched| watched.names(Path::new(was)));
        let source = renamed
            .after
            .as_deref()
            .and_then(|bytes| std::str::from_utf8(bytes).ok());
        let header = source.and_then(|source| RootHeader::read(split(source).front));
        if let Some(type_id) = header.as_ref().and_then(|header| header.text("type"))
            && named
        {
            let stub = roots::points_to(type_id, is);
            // Somebody else's file at that place stays: then the links lead to it.
            let _ = self
                .store
                .create_inside(work, Path::new(was), stub.as_bytes(), true);
        }
    }

    /// The last text of `id` that could be read, when what its file holds now cannot.
    pub(super) fn good_text(&self, work_id: &str, id: &str, now: &[u8]) -> Option<Vec<u8>> {
        self.outside
            .as_ref()
            .filter(|watched| watched.work_id == work_id)
            .and_then(|watched| watched.good_text(Path::new(id), now))
            .map(<[u8]>::to_vec)
    }
}

impl Engine {
    /// From now on the texts of this work are watched. The phone watches none: it has no other program there.
    pub(super) fn watch_texts(
        &self,
        state: &mut State,
        work_id: &str,
        directory: &Directory,
        last_here: Option<SystemTime>,
    ) {
        if self.phone {
            return;
        }
        state.store.watch_texts(Some(directory.path()));
        state.outside = Some(Watched::new(work_id, directory.clone(), last_here));
    }

    /// The last text of `id` that could be read, when what its file holds now cannot.
    pub(super) fn good_text(&self, work_id: &str, id: &str, now: &[u8]) -> Option<Vec<u8>> {
        lock(&self.state).good_text(work_id, id, now)
    }

    /// The words another program changed in a text of the open work, since the author was told: its fields, then its paragraphs.
    ///
    /// # Errors
    /// When the author was told nothing of that text, or it cannot be read.
    pub fn outside_passages(
        &self,
        work_id: &str,
        id: &str,
    ) -> Result<Vec<OutsidePassage>, EngineError> {
        let state = lock(&self.state);
        let work = state.work(work_id)?;
        let before = state.told_before(work_id, id)?.unwrap_or_default();
        drop(state);
        let now = Directory::open(&work)?.read(Path::new(id))?;
        let text = |bytes: Vec<u8>| {
            String::from_utf8(bytes)
                .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))
        };
        let (before, now) = (text(before)?, text(now)?);
        let header = RootHeader::read(split(&now).front);
        let type_id = header.as_ref().and_then(|header| header.text("type"));
        let kinds = &self.root_types_for(&work);
        let kind = kinds.iter().find(|kind| Some(kind.id.as_str()) == type_id);
        let label = |key: &str| {
            kind.and_then(|kind| kind.fields.iter().find(|field| field.key == key))
                .map_or_else(|| key.to_owned(), |field| field.label.clone())
        };
        Ok(changed_passages(&before, &now)
            .into_iter()
            .map(|passage| shown(passage, label))
            .collect())
    }

    /// Puts back what a text said before the change the author was told: what another program wrote is in a version. A text that is
    /// missing comes back to its place, and one that cannot be read is again as it last was.
    ///
    /// # Errors
    /// When the author was told nothing of that text, when it was not there before, or when it cannot be written.
    pub fn take_back_outside(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let work = Directory::open(&state.work(work_id)?)?;
        let path = Path::new(id);
        let now = work.read(path).ok();
        let good = now
            .as_ref()
            .and_then(|now| state.good_text(work_id, id, now));
        let before = good.map_or_else(|| state.told_before(work_id, id), |good| Ok(Some(good)))?;
        let before = before
            .ok_or_else(|| EngineError::Invalid("the text was not there before".to_owned()))?;
        match &now {
            Some(now) => state
                .store
                .write_inside(&work, path, &before, &store::hash(now))
                .map_err(super::refused)?,
            None => state.store.create_inside(&work, path, &before, true)?,
        }
        self.tell_the_editor(&mut state, &work.path().join(path), &before);
        drop(state);
        self.version(Moment::Now);
        Ok(())
    }

    /// Adds to `findings` the texts of the open work that another program left so that they cannot be read. A root among them is not
    /// said twice.
    pub(super) fn with_unreadable(
        &self,
        work_id: &str,
        mut findings: Vec<HealthFinding>,
    ) -> Vec<HealthFinding> {
        let state = lock(&self.state);
        let Some(watched) = state
            .outside
            .as_ref()
            .filter(|watched| watched.work_id == work_id)
        else {
            return findings;
        };
        for (path, good) in watched.unreadable() {
            let Some(id) = path.to_str() else { continue };
            findings.retain(
                |found| !matches!(found, HealthFinding::MalformedRoot { path } if path == id),
            );
            findings.push(HealthFinding::Unreadable {
                place: place_in(id),
                id: id.to_owned(),
                title: name_of(&watched.work, id, &String::from_utf8_lossy(good)),
            });
        }
        findings
    }

    /// The author looked at what other programs changed: only a new change is told again.
    pub fn outside_seen(&self, work_id: &str) {
        if let Some(watched) = lock(&self.state)
            .outside
            .as_mut()
            .filter(|watched| watched.work_id == work_id)
        {
            watched.seen();
        }
    }

    /// The tree of a work as its folder is now.
    ///
    /// # Errors
    /// When the work is not in the space.
    pub fn tree_on_disk(&self, work_id: &str) -> Result<TreeEdit, EngineError> {
        let work = self.work(work_id)?;
        Ok(super::tree_actions::tree_now(
            &Directory::open(&work)?,
            &self.work_kit(&work),
        ))
    }
}

impl State {
    fn told_before(&self, work_id: &str, id: &str) -> Result<Option<Vec<u8>>, EngineError> {
        self.outside
            .as_ref()
            .filter(|watched| watched.work_id == work_id)
            .and_then(|watched| watched.before(Path::new(id)))
            .cloned()
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }
}

pub(super) fn shown(passage: ChangedPassage, label: impl Fn(&str) -> String) -> OutsidePassage {
    OutsidePassage {
        label: passage.key.as_deref().map(label),
        pieces: passage
            .pieces
            .into_iter()
            .map(|piece| OutsidePiece {
                kind: match piece.kind {
                    PieceKind::Same => OutsidePieceKind::Same,
                    PieceKind::Removed => OutsidePieceKind::Removed,
                    PieceKind::Added => OutsidePieceKind::Added,
                },
                text: piece.text,
            })
            .collect(),
    }
}
