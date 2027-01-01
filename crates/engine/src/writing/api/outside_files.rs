//! Watches every text of the open work for what other programs do to it, keeps versions of it, follows a text that changed place, and
//! tells the app once. The open part is reloaded by its own watcher, which does not wait.

use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::SystemTime;

use vivarium_core::{RootHeader, split};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::{Level, Line, note};
use crate::engine::{Engine, EngineEvent, State, lock_state};
use crate::roots;
use crate::store::layout::PlaceKind;
use crate::store::version_names::{AUTOMATIC, OUTSIDE};
use crate::store::{self, Directory, LastVersion, Moment, Outcome, Texts};
use crate::story::continuity::place_in;
use crate::story::index::HealthFinding;
use crate::team::tools::Now;
use crate::tree::api::tree_actions;
use crate::tree::payload::TreeEdit;
use crate::writing::api::landing;
use crate::writing::api::recorder::record_due;
use crate::writing::event::WritingEvent;
use crate::writing::outside_files::{
    LOOK, OutsideFile, OutsideKind, OutsideNotice, POINTS_ELSEWHERE, Turned, WRITING, Watched,
    Work, as_they_are, did_since, has_its_version, last_change, name_of, passages_between,
    readable,
};
use crate::writing::payload::OutsidePassage;

/// Starts the thread that watches the texts of whatever work is open.
pub(crate) fn start(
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
        let Some(work) = lock_state(&state).watched_work() else {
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
        if notice.is_some_and(|notice| {
            events
                .send(WritingEvent::FilesChangedOutside(notice).into())
                .is_err()
        }) {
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
    lock_state(state).outside_files(&work.work_id, &now, first)
}

/// Keeps what other programs left in a version, follows what has another place, and says it. Its turn may be long in coming, while
/// git works for something else: what Vivarium did to those texts meanwhile counts too.
fn settle(
    state: &Mutex<State>,
    (recording, events): (&Mutex<()>, &Sender<EngineEvent>),
    now: &Now,
    work: &Work,
    mut turned: Vec<Turned>,
) -> Option<OutsideNotice> {
    let one_at_a_time = lock(recording);
    // What Vivarium saved goes first into a version of its own: it is what the texts said before.
    record_due(state, events, Moment::Now);
    let mut taken_in = 0;
    let kept = {
        let mut state = lock_state(state);
        state.take_in_since(work, &mut turned, &mut taken_in);
        state.store.keeps_versions(work.space.path())
    };
    if kept {
        keep_together(events, now, work, &turned);
    }
    drop(one_at_a_time);
    let mut state = lock_state(state);
    state.take_in_since(work, &mut turned, &mut taken_in);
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

/// Puts what the texts say now into one version, so that one before it has what they said. Whoever calls this holds the lock that
/// keeps recordings one at a time.
fn keep_together(events: &Sender<EngineEvent>, now: &Now, work: &Work, turned: &[Turned]) {
    let mut files: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    for one in turned.iter().filter(|one| !has_its_version(work, one)) {
        files.extend(
            one.was
                .iter()
                .chain(&one.left)
                .map(|was| (was.clone(), None)),
        );
        files.push((one.path.clone(), one.after.clone()));
    }
    // The lock of the files is for the read alone: her saves go on while git records.
    let read = store::review::lock_at(&work.work).map(|_files| as_they_are(&work.work, turned));
    let Ok(current) = read else {
        return;
    };
    let record = |files: &[_], subject| {
        store::record_together(work.space.path(), &work.work, files, subject, &now()).is_some()
    };
    let theirs = record(&files, OUTSIDE);
    // What Vivarium did since is what the last version says.
    let since = record(&current, AUTOMATIC);
    if theirs || since {
        let _ = events.send(WritingEvent::VersionsChanged.into());
    }
}

/// Whether nothing is left to look at of a change Vivarium wrote over before it was told: it removed the text or made it again, or
/// had one that could not be read put right.
fn undone(work: &Directory, one: &Turned) -> bool {
    if !one.overtaken {
        return false;
    }
    let there = store::text_stamp(&work.path().join(&one.path)).is_some();
    let now = work.read(&one.path);
    let mended = one.kind == OutsideKind::Unreadable
        && now.is_ok_and(|now| readable(&now, one.before.as_deref()));
    there != one.after.is_some() || mended
}

/// The changes as the app tells them, leaving out the files that are no text of the author's: what a folder says of itself, and the
/// ones that only say where another is. Neither is one that was undone since.
fn told(work: &Directory, state: &mut State, turned: Vec<Turned>) -> Vec<OutsideFile> {
    let Some(watched) = &mut state.outside else {
        return Vec::new();
    };
    let mut files = Vec::new();
    let tree = OnceCell::new();
    for one in turned.into_iter().filter(|one| !undone(work, one)) {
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
            name: name_of(work, &tree, id, &source),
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

impl State {
    /// Whether the texts in `directory` are the ones watched for `work_id`, and the store has noted since then what it did to them.
    fn watches(&self, work_id: &str, directory: &Directory) -> bool {
        self.store.watches_texts_in(directory.path())
            && self
                .outside
                .as_ref()
                .is_some_and(|watched| watched.work_id == work_id && watched.work.is_current())
    }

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
        first: Option<Option<LastVersion>>,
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
                let hers = watched.begin(kept, |path, bytes| store.wrote_these(path, bytes));
                store.keep_copies(&watched.work, &hers);
            }
            watched.compare(now);
        }
        watched.settled(writing)
    }

    /// Takes into `turned` what Vivarium did since they were ready and has not been taken in yet: `taken_in` counts what has.
    fn take_in_since(&self, work: &Work, turned: &mut [Turned], taken_in: &mut usize) {
        let done = self.store.own_so_far();
        did_since(
            &work.work,
            turned,
            done.get(*taken_in..).unwrap_or_default(),
        );
        *taken_in = done.len();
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
    pub(crate) fn good_text(&self, work_id: &str, id: &str, now: &[u8]) -> Option<Vec<u8>> {
        self.outside
            .as_ref()
            .filter(|watched| watched.work_id == work_id)
            .and_then(|watched| watched.good_text(Path::new(id), now))
            .map(<[u8]>::to_vec)
    }
}

impl Engine {
    /// From now on the texts of this work are watched. The phone watches none: it has no other program there. Of a work watched already
    /// nothing is forgotten: the app opens the open work again to read its tree, with changes she was told and has not looked at.
    pub(crate) fn watch_texts(
        &self,
        state: &mut State,
        work_id: &str,
        directory: &Directory,
        last_here: Option<SystemTime>,
    ) {
        if self.phone || state.watches(work_id, directory) {
            return;
        }
        state.store.watch_texts(Some(directory.path()));
        state.outside = Some(Watched::new(work_id, directory.clone(), last_here));
    }

    /// The last text of `id` that could be read, when what its file holds now cannot.
    pub(crate) fn good_text(&self, work_id: &str, id: &str, now: &[u8]) -> Option<Vec<u8>> {
        self.state().good_text(work_id, id, now)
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
        let state = self.state();
        let work = state.work(work_id)?;
        let before = state.told_before(work_id, id)?.unwrap_or_default();
        drop(state);
        let now = Directory::open(&work)?.read(Path::new(id))?;
        let text = |bytes: Vec<u8>| {
            String::from_utf8(bytes)
                .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))
        };
        let (before, now) = (text(before)?, text(now)?);
        Ok(passages_between(&work, [&before, &now]))
    }

    /// Puts back what a text said before the change the author was told. A text that is missing comes back to its place, and one that
    /// cannot be read is again as it last was.
    ///
    /// # Errors
    /// When the author was told nothing of that text, when it was not there before, when what it says now cannot go into a version, or
    /// when it cannot be written.
    pub fn take_back_outside(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        let before = {
            let state = self.state();
            let now = Directory::open(&state.work(work_id)?)?.read(Path::new(id));
            match now.ok().and_then(|now| state.good_text(work_id, id, &now)) {
                Some(good) => Some(good),
                None => state.told_before(work_id, id)?,
            }
        };
        let before = before
            .ok_or_else(|| EngineError::Invalid("the text was not there before".to_owned()))?;
        self.put_back_text(work_id, id, &before)?;
        self.version(Moment::Now);
        // Every window: she may have asked from Ajustes, and the work's own still tells of the change.
        self.tell(WritingEvent::TakenBack {
            work_id: work_id.to_owned(),
            id: id.to_owned(),
        });
        Ok(())
    }

    /// Has a text say what it said `before`. What it says now goes into a version first, whoever wrote it: it is not written over when
    /// it cannot, nor when it changes meanwhile.
    pub(crate) fn put_back_text(
        &self,
        work_id: &str,
        id: &str,
        before: &[u8],
    ) -> Result<(), EngineError> {
        let path = Path::new(id);
        let (work, now) = self.kept_as_it_is(work_id, path)?;
        let mut state = self.state();
        let _files = store::review::lock_at(&work)?;
        match now {
            Some(now) => state
                .store
                .write_inside(&work, path, before, &store::hash(&now))?,
            None => state.store.create_inside(&work, path, before, true)?,
        }
        self.tell_the_editor(&mut state, &work.path().join(path), before);
        Ok(())
    }

    /// Puts what a text of the work says now into a version, and says what that is, with the folder of the work: nothing when the file
    /// is gone.
    fn kept_as_it_is(
        &self,
        work_id: &str,
        path: &Path,
    ) -> Result<(Directory, Option<Vec<u8>>), EngineError> {
        let (space, work, now) = {
            let mut state = self.state();
            let space = state.root()?.to_path_buf();
            let work = Directory::open(&state.work(work_id)?)?;
            let now = work.read(path).ok();
            if let Some(now) = &now {
                let kept = [(path.to_path_buf(), now.clone())];
                state.store.keep_copies(&work, &kept);
            }
            (space, work, now)
        };
        let refused = self.version(Moment::Now) == Outcome::Failed;
        let file = Path::new(work_id).join(path);
        if refused
            || !now
                .as_deref()
                .is_none_or(|now| in_history(&space, &file, now))
        {
            return Err(EngineError::SaveFailed(
                "a copy could not be put in the history".to_owned(),
            ));
        }
        Ok((work, now))
    }

    /// Adds to `findings` the texts of the open work that another program left so that they cannot be read. A root or a note among
    /// them is not said twice.
    pub(crate) fn with_unreadable(
        &self,
        work_id: &str,
        mut findings: Vec<HealthFinding>,
    ) -> Vec<HealthFinding> {
        let state = self.state();
        let Some(watched) = state
            .outside
            .as_ref()
            .filter(|watched| watched.work_id == work_id)
        else {
            return findings;
        };
        let tree = OnceCell::new();
        for (path, good) in watched.unreadable() {
            let Some(id) = path.to_str() else { continue };
            findings.retain(|found| match found {
                HealthFinding::MalformedRoot { path: said }
                | HealthFinding::Unreadable { id: said, .. } => said != id,
                _ => true,
            });
            findings.push(HealthFinding::Unreadable {
                place: place_in(id),
                id: id.to_owned(),
                title: name_of(&watched.work, &tree, id, &String::from_utf8_lossy(good)),
            });
        }
        findings
    }

    /// The author looked at what other programs changed: only a new change is told again.
    pub fn outside_seen(&self, work_id: &str) {
        if let Some(watched) = self
            .state()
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
        Ok(tree_actions::tree_now(
            &Directory::open(&work)?,
            &self.work_kit(&work),
        ))
    }
}

/// Whether no words are lost by writing over `file`, which holds `bytes`: the last version of it has them, or the space keeps no
/// versions. A part held for the version of its close goes into no other one.
fn in_history(space: &Path, file: &Path, bytes: &[u8]) -> bool {
    !store::creation::keeps_versions(space)
        || store::last_saved(space, file).is_some_and(|saved| saved.bytes == bytes)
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
