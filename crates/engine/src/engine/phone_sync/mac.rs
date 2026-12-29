//! The Mac's side of a sync once it holds every file the phone named: it decides everything first (`deciding.rs`), notes what it is
//! about to do, does it one file at a time, records it in the history and tells the phone what it holds now.

use crate::trouble_log::Heeded;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use super::super::Engine;
use super::deciding::{Deciding, Doing, Outcome};
use super::landing::NotDone;
use super::matching::{Files, Item, Side, matched, renamed_works};
use super::{Inbox, current, is_text, sweep, taken_of};
use crate::store::{self, A_FOLDER, Directory, HeldHistory, Ledger, Past, Planned, hash};
use crate::sync::{
    Agreed, Begin, FileState, Found, LeftOut, Listing, MAX_MATERIALIZED, Merged, Moved, Place,
    SyncContext, covers, list, moved_path, rekey,
};

/// The biggest file of the Mac's own that a sync puts in the history.
const KEPT_WHOLE: u64 = 1024 * 1024;

/// The file where the Mac notes what it takes of a phone's sync, in its folder.
fn note_at<'a>(context: &'a SyncContext<'_>) -> Option<(Directory, &'a str)> {
    let name = context.noted.file_name()?.to_str()?;
    let folder = context.noted.parent()?;
    std::fs::create_dir_all(folder).ok()?;
    Some((Directory::open(folder).ok()?, name))
}

/// What the Mac noted of this phone's last sync.
pub(super) fn last_sync(context: &SyncContext<'_>) -> Option<Past> {
    let (folder, name) = note_at(context)?;
    Past::read(&folder, name)
}

/// Starts the note of the sync `id`, in place of the last one. What the last one wrote and the history may not hold goes on in it, and
/// comes back.
pub(super) fn start_note(
    context: &SyncContext<'_>,
    id: &str,
    space: Option<String>,
) -> Option<(Ledger, Vec<String>)> {
    let (folder, name) = note_at(context)?;
    let unrecorded: Vec<Planned> = Past::read(&folder, name)
        .filter(|past| !past.recorded)
        .map(|past| past.paths().map(only_the_path).collect())
        .unwrap_or_default();
    let mut ledger = Ledger::start(&folder, name, id, space).ok()?;
    ledger.plan(&unrecorded).ok()?;
    Some((ledger, unrecorded.into_iter().map(|one| one.at).collect()))
}

/// Whether there is something at a path or, for a folder, below it.
fn holds<T>(files: &BTreeMap<String, T>, at: &str) -> bool {
    files.keys().any(|path| covers([at], path))
}

fn only_the_path(path: &str) -> Planned {
    Planned {
        at: path.to_owned(),
        before: None,
        after: None,
        agreed: Vec::new(),
    }
}

/// Goes on with the note of the sync `id`, when it is the last one.
pub(crate) fn go_on(context: &SyncContext<'_>, id: &str) -> Option<Ledger> {
    let (folder, name) = note_at(context)?;
    Ledger::go_on(&folder, name, id).ok().flatten()
}

/// The Mac's side of a sync while it goes.
struct Taking<'a> {
    engine: &'a Engine,
    root: &'a Path,
    space: &'a Directory,
    begin: &'a Begin,
    inbox: Inbox<'a>,
    ledger: Ledger,
    /// What both last held, by the names the Mac has by now.
    base: Files,
    /// What the phone holds, by the same names.
    phone: Files,
    /// What the phone says of each file that is not as both last held it, by the same names.
    said: BTreeMap<String, Told<'a>>,
    /// What waited to be moved when the last sync ended.
    places: Vec<Place>,
    mac: BTreeMap<String, Found>,
    listing: Listing,
    /// The texts of the files that are not where they were, by their hash, once one was looked for.
    behind: OnceCell<BTreeMap<String, Vec<u8>>>,
    /// The works whose folder the Mac renamed: its old name on the phone, and the Mac's.
    renamed: Vec<(String, String)>,
    /// The works whose folder has another name than both last had, whoever gave it: that name, and the one it has by now.
    renames: Vec<(String, String)>,
    /// Files that are not where the history has them, or not as it has them, whoever did it.
    unrecorded: BTreeSet<String>,
    /// The files that wait for her choice, wherever each side has them.
    unsettled: Vec<String>,
    /// What the history gets, by path.
    written: BTreeMap<String, Option<store::Bytes>>,
    merged: Merged,
}

/// Takes a phone's changes in.
pub(super) fn merge(
    engine: &Engine,
    (root, space): (&Path, &Directory),
    context: &SyncContext<'_>,
    begin: &Begin,
    history: Option<HeldHistory>,
) -> Result<Merged, &'static str> {
    sweep(context.inbox);
    let (ledger, unrecorded) = start_note(context, &begin.id, engine.space_id()).ok_or("busy")?;
    let named = begin.changed.iter().chain(&begin.later);
    let known = begin.base.keys().chain(named.map(|state| &state.path));
    let mut listing = list(space, known).map_err(|_| "noSpace")?;
    let mac = std::mem::take(&mut listing.files);
    let mut run = Taking {
        engine,
        root,
        space,
        begin,
        inbox: Inbox::new(context.inbox),
        ledger,
        base: begin.base.clone(),
        phone: phone_files(begin),
        said: told(begin)
            .map(|told| (told.state.path.clone(), told))
            .collect(),
        places: begin.places.clone(),
        mac,
        listing,
        behind: OnceCell::new(),
        renamed: Vec::new(),
        unrecorded: unrecorded.into_iter().collect(),
        renames: Vec::new(),
        unsettled: Vec::new(),
        written: BTreeMap::new(),
        merged: Merged::default(),
    };
    // What the Mac left out of its listing stays as each side has it.
    run.merged.left = run.listing.left.clone();
    run.merged.waits = run
        .listing
        .left
        .iter()
        .map(|out| out.path.clone())
        .collect();
    run.rename_works()?;
    let outcomes = run.decide();
    run.perform(outcomes)?;
    engine.moves_wait(context.noted, &run.merged.places);
    run.keep_mac_texts();
    run.record(history)
}

/// What the phone says of one of its files.
#[derive(Clone, Copy)]
struct Told<'a> {
    state: &'a FileState,
    /// Its text comes in another round.
    later: bool,
}

/// What the phone says of its files, in this round and in the ones to come.
fn told(begin: &Begin) -> impl Iterator<Item = Told<'_>> {
    let as_told = |later| move |state| Told { state, later };
    let now = begin.changed.iter().map(as_told(false));
    now.chain(begin.later.iter().map(as_told(true)))
}

/// The phone's files as it says they are.
fn phone_files(begin: &Begin) -> Files {
    let mut files = begin.base.clone();
    for Told { state, .. } in told(begin) {
        match &state.hash {
            Some(hash) => files.insert(state.path.clone(), hash.clone()),
            None => files.remove(&state.path),
        };
    }
    files
}

impl Taking<'_> {
    /// Leaves files as each side has them, and says why.
    fn leave(&mut self, paths: &[String], reason: &str) {
        let said = |path: &String| self.merged.left.iter().any(|out| &out.path == path);
        if let Some(path) = paths.last().filter(|path| !said(path)) {
            self.merged.left.push(LeftOut::new(path, reason));
        }
        self.merged.waits.extend(paths.iter().cloned());
    }

    fn deciding(&self) -> Deciding<'_> {
        Deciding {
            engine: self.engine,
            root: self.root,
            space: self.space,
            inbox: &self.inbox,
            commit: &self.begin.base_commit,
            renames: &self.renames,
            mac: &self.mac,
            listing: &self.listing,
            snapshots: &self.begin.snapshots,
            behind: &self.behind,
        }
    }

    fn mac_files(&self) -> Files {
        self.mac
            .iter()
            .map(|(path, found)| (path.clone(), found.hash.clone()))
            .collect()
    }

    /// A work's folder that has another name on one side takes it on the other. When each gave it a different one, the Mac's stands.
    fn rename_works(&mut self) -> Result<(), &'static str> {
        let known = self.known_places(true);
        let mac = self.mac_files();
        let (on_phone, on_mac) = {
            let deciding = self.deciding();
            let side = |files, unknown, known| Side {
                files,
                unknown,
                text: &|_| None,
                known,
            };
            let unknown = |path: &str| deciding.unknown(path);
            (
                renamed_works(&self.base, &side(&self.phone, &|_| false, &known[0])),
                renamed_works(&self.base, &side(&mac, &unknown, &known[1])),
            )
        };
        for (was, now) in &on_mac {
            let theirs = on_phone.iter().find(|(old, _)| old == was);
            let from = theirs.map_or(was, |(_, new)| new);
            if from == now {
                self.merged.agreed.push(moved(was, now));
            } else {
                self.merged.moved.push(Moved {
                    was: was.clone(),
                    from: from.clone(),
                    to: now.clone(),
                });
                self.renamed.push((was.clone(), now.clone()));
            }
            self.phone_calls(from, now);
            self.follow_work(was, now);
        }
        for (was, now) in &on_phone {
            if !on_mac.iter().any(|(old, _)| old == was) {
                self.rename_work(was, now)?;
            }
        }
        Ok(())
    }

    /// From here on, what the phone has at `from` is known by the name `to`.
    fn phone_calls(&mut self, from: &str, to: &str) {
        rekey(&mut self.phone, from, to);
        let paths = self.said.keys().filter(|path| covers([from], path));
        for path in paths.cloned().collect::<Vec<_>>() {
            let now = moved_path(&path, from, to).unwrap_or_else(|| path.clone());
            // What it says of a file that is there is said in place of one that is not.
            if let Some(told) = self.said.remove(&path) {
                self.said.insert(now, told);
            }
        }
    }

    /// Where an earlier sync found each file that moved, or each work's folder, on the phone and on the Mac. The phone still tells
    /// what waits by the name both had: from here on it is known by the one the phone gave it.
    fn known_places(&mut self, folders: bool) -> [Vec<(String, String)>; 2] {
        let mut known = [Vec::new(), Vec::new()];
        let mut waited = self.places.clone();
        waited.retain(|place| place.was.contains('/') != folders);
        for Place { was, phone, mac } in waited {
            if phone != was && holds(&self.phone, &was) && !holds(&self.phone, &phone) {
                self.phone_calls(&was, &phone);
                known[0].push((was.clone(), phone.clone()));
            }
            // The Mac may have moved it by itself since, when she closed it.
            let there = |at: &&String| *at != &was && holds(&self.mac, at);
            if let Some(now) = [&mac, &phone].into_iter().find(there) {
                known[1].push((was.clone(), now.clone()));
            }
        }
        known
    }

    /// Something the phone moved and the Mac cannot move now: both go on calling it as the Mac does.
    fn cannot_move(&mut self, was: &str, now: &str, reason: &str) {
        self.phone_calls(now, was);
        self.merged.left.push(LeftOut::new(now, reason));
        self.merged.places.push(Place {
            was: was.to_owned(),
            phone: now.to_owned(),
            mac: was.to_owned(),
        });
    }

    /// Gives a work's folder on the Mac the name it has on the phone, with everything in it.
    fn rename_work(&mut self, was: &str, now: &str) -> Result<(), &'static str> {
        let planned = Planned {
            at: now.to_owned(),
            before: None,
            after: Some(A_FOLDER.to_owned()),
            agreed: vec![moved(was, now)],
        };
        let number = self.ledger.plan([&planned]).map_err(|_| "busy")?;
        stop::here(self.space);
        // Read before they change place: the history lists each at its old name and at its new one.
        let carried = self.texts_below(was);
        let done = self.engine.take_to(self.space, was, now);
        self.ledger
            .note(number, done.is_ok())
            .noted("sync", "ledger-not-noted");
        if let Err(not_done) = done {
            self.cannot_move(was, now, not_done.reason());
            return Ok(());
        }
        for (path, bytes) in carried {
            let to = moved_path(&path, was, now).unwrap_or_else(|| path.clone());
            self.written.insert(path, None);
            self.written.insert(to, Some(bytes));
        }
        self.merged.agreed.extend(planned.agreed);
        self.merged.taken += 1;
        self.follow_work(was, now);
        rekey(&mut self.mac, was, now);
        let left = self.listing.left.iter_mut().chain(&mut self.merged.left);
        let paths = left.map(|out| &mut out.path);
        for path in paths.chain(&mut self.merged.waits) {
            if let Some(now) = moved_path(path, was, now) {
                *path = now;
            }
        }
        Ok(())
    }

    /// From here on, what both had in the folder `was` is known by its new name; the history still has it by the old one.
    fn follow_work(&mut self, was: &str, now: &str) {
        self.engine.tree_is_called(was, now);
        let had = self.base.keys().filter(|path| covers([was], path));
        let places = had.flat_map(|path| [Some(path.clone()), moved_path(path, was, now)]);
        // What the phone does not say both had, the history may have by the old name all the same.
        let by_the_old = self.mac.keys().map(|path| moved_path(path, now, was));
        self.unrecorded.extend(places.chain(by_the_old).flatten());
        self.renames.push((was.to_owned(), now.to_owned()));
        rekey(&mut self.base, was, now);
        for place in &mut self.places {
            for path in [&mut place.was, &mut place.phone, &mut place.mac] {
                if let Some(now) = moved_path(path, was, now).filter(|_| path.contains('/')) {
                    *path = now;
                }
            }
        }
    }

    /// The texts of a folder of the Mac's, as far as they fit in memory.
    fn texts_below(&self, folder: &str) -> Vec<(String, store::Bytes)> {
        let mut room = MAX_MATERIALIZED;
        self.mac
            .iter()
            .filter(|(path, _)| covers([folder], path))
            .filter_map(|(path, found)| {
                room = room.checked_sub(found.size)?;
                Some((path.clone(), Arc::new(current(self.space, path)?)))
            })
            .collect()
    }

    /// Every file either side holds, or both held, as both know it.
    fn items(&mut self) -> Vec<Item> {
        let known = self.known_places(false);
        let (mac, deciding) = (self.mac_files(), self.deciding());
        let as_text =
            |bytes: Option<Vec<u8>>| String::from_utf8(bytes.filter(|b| is_text(b))?).ok();
        matched(
            &self.base,
            &Side {
                files: &self.phone,
                unknown: &|_| false,
                text: &|path| {
                    let bytes = self.inbox.get(self.phone.get(path)?).ok()?;
                    as_text(Some((*bytes).clone()))
                },
                known: &known[0],
            },
            &Side {
                files: &mac,
                unknown: &|path| deciding.unknown(path),
                text: &|path| as_text(current(self.space, path)),
                known: &known[1],
            },
            &|path| as_text(deciding.known(&[path], self.base.get(path)?)),
        )
    }

    /// Decides every file. What waits is left as each side has it.
    fn decide(&mut self) -> Vec<Outcome> {
        let (mut outcomes, mut waiting) = (Vec::new(), Vec::new());
        for mut item in self.items() {
            self.keep_in_place(&mut item);
            let around = item.places();
            let waits = self.merged.waits.iter().map(String::as_str);
            if around.iter().any(|path| covers(waits.clone(), path)) {
                waiting.push((around, None));
                continue;
            }
            let decided = self.deciding().decide(&item);
            match decided {
                Ok(outcome) => outcomes.push(outcome),
                // Its text comes in another round, which settles it.
                Err(_) if self.comes_later(&item) => waiting.push((around, None)),
                Err(reason) => waiting.push((around, Some(reason))),
            }
        }
        for outcome in &mut outcomes {
            let planned = outcome.steps.iter_mut();
            let agreed = planned.flat_map(|(planned, _)| &mut planned.agreed);
            for agreed in agreed.chain(&mut outcome.agreed).chain(&mut outcome.met) {
                on_the_phone(agreed, &self.renamed);
            }
        }
        for (around, reason) in waiting {
            match reason {
                Some(reason) => self.leave(&around, reason),
                None => self.merged.waits.extend(around),
            }
        }
        outcomes
    }

    /// A file the phone moved and she has open on the Mac stays where it is until she closes it, and goes on taking what the phone
    /// writes in it.
    fn keep_in_place(&mut self, item: &mut Item) {
        let (Some(base), Some(phone), Some(mac)) = (&item.base, &mut item.phone, &item.mac) else {
            return;
        };
        if phone.path == base.path || mac.path != base.path {
            return;
        }
        if let Some(reason) = self.engine.keeps_its_place(self.space, &mac.path) {
            let now = std::mem::replace(&mut phone.path, base.path.clone());
            self.cannot_move(&base.path, &now, reason);
        }
    }

    fn comes_later(&self, item: &Item) -> bool {
        let phone = item.phone.as_ref();
        let told = phone.and_then(|phone| self.said.get(&phone.path));
        told.is_some_and(|told| told.later)
    }

    /// Does what was decided, one file at a time, noting it before and after.
    fn perform(&mut self, outcomes: Vec<Outcome>) -> Result<(), &'static str> {
        let planned = outcomes
            .iter()
            .flat_map(|outcome| outcome.steps.iter().map(|(planned, _)| planned));
        let mut number = self.ledger.plan(planned).map_err(|_| "busy")?;
        for mut outcome in outcomes {
            if let Some((was, is)) = &outcome.followed {
                // Another app moved it on the Mac, and left its notes behind.
                let hidden = self.engine.bring_notes(self.space, was, is);
                self.changed_place(hidden);
                // Or Vivarium did when she closed it. Either way the history does not have it there yet.
                self.unrecorded.insert(is.clone());
            }
            self.unrecorded.extend(outcome.gone.take());
            self.merged.agreed.extend(outcome.met.take());
            let steps = std::mem::take(&mut outcome.steps);
            let moves = steps.iter().find_map(|(_, doing)| match doing {
                Doing::Move { from, to } => Some((from.clone(), to.clone())),
                _ => None,
            });
            match self.take_steps(steps, &mut number) {
                Ok(()) => self.settle(outcome),
                Err(not_done) => {
                    self.leave(&outcome.around, not_done.reason());
                    if let Some((was, now)) = moves.filter(|(was, _)| self.mac.contains_key(was)) {
                        self.cannot_move(&was, &now, not_done.reason());
                    }
                }
            }
        }
        Ok(())
    }

    /// Takes the steps of one file, noting each. After one that cannot be done now, none is.
    fn take_steps(
        &mut self,
        steps: Vec<(Planned, Doing)>,
        number: &mut usize,
    ) -> Result<(), NotDone> {
        let mut done = Ok(());
        for (planned, doing) in steps {
            if done.is_ok() {
                stop::here(self.space);
                done = self.step(&planned, doing);
            }
            self.ledger
                .note(*number, done.is_ok())
                .noted("sync", "ledger-not-noted");
            *number += 1;
            if done.is_ok() {
                self.merged.agreed.extend(planned.agreed);
                self.merged.taken += 1;
            }
        }
        done
    }

    /// Tells the phone what became of a file.
    fn settle(&mut self, outcome: Outcome) {
        if outcome.conflict.is_some() {
            self.unsettled.extend(outcome.around);
        }
        self.merged.agreed.extend(outcome.agreed);
        self.merged.moved.extend(outcome.moved);
        self.merged.conflicts.extend(outcome.conflict);
        let twice = outcome.twice.as_deref();
        let left = twice.map(|path| LeftOut::new(path, LeftOut::TWICE));
        self.merged.left.extend(left);
    }

    fn step(&mut self, planned: &Planned, doing: Doing) -> Result<(), NotDone> {
        let at = planned.at.as_str();
        match doing {
            Doing::Write(bytes) => {
                self.engine
                    .land(self.space, at, planned.before.as_deref(), &bytes)?;
                self.holds(at, bytes);
            }
            Doing::Remove => {
                let before = planned.before.as_deref().unwrap_or_default();
                self.engine.take_away(self.space, at, before)?;
                self.mac.remove(at);
                self.written.insert(at.to_owned(), None);
            }
            Doing::Move { from, to } => {
                let hidden = self.engine.take_to(self.space, &from, &to)?;
                self.changed_place(hidden);
                self.changed_place(vec![(from.clone(), to.clone())]);
                if let Some(found) = self.mac.remove(&from) {
                    self.mac.insert(to, found);
                }
            }
        }
        Ok(())
    }

    /// Files that are at another place now, or changed where they are, for the history: where each was, and where it is.
    fn changed_place(&mut self, places: Vec<(String, String)>) {
        for (was, is) in places {
            if let Ok(bytes) = self.space.read(Path::new(&is)) {
                if was != is {
                    self.written.insert(was, None);
                }
                self.written.insert(is, Some(Arc::new(bytes)));
            }
        }
    }

    fn holds(&mut self, path: &str, bytes: store::Bytes) {
        self.mac.insert(path.to_owned(), found(&bytes));
        self.written.insert(path.to_owned(), Some(bytes));
    }

    /// The Mac's own texts the phone is about to receive go into the Mac's history too, whether Vivarium or another program wrote
    /// them: the history must hold what the phone will be based on, at the place where it is, or a later join could not find what both
    /// started from. And what is not at its place on the Mac any more is not there in the history either.
    fn keep_mac_texts(&mut self) {
        let done: BTreeSet<String> = self.written.keys().cloned().collect();
        let mut kept = 0_u64;
        let mut texts = Vec::new();
        for (path, found) in &self.mac {
            // A text both have but did not start from is one each wrote alike: the history may not have it.
            let on_both = [&self.base, &self.phone]
                .iter()
                .all(|files| files.get(path) == Some(&found.hash));
            if (on_both && !self.unrecorded.contains(path))
                || done.contains(path)
                || found.size > KEPT_WHOLE
                || kept + found.size > MAX_MATERIALIZED
            {
                continue;
            }
            if let Some(bytes) = current(self.space, path) {
                kept += found.size;
                texts.push((path.clone(), Some(Arc::new(bytes))));
            }
        }
        let gone = |path: &&String| !self.mac.contains_key(*path) && !self.deciding().unknown(path);
        let gone = self.unrecorded.iter().filter(gone);
        texts.extend(
            gone.filter(|path| !done.contains(*path))
                .map(|path| (path.clone(), None)),
        );
        self.written.extend(texts);
    }

    /// A text the history gets by the name it has now is not there any more by one that differs from it only in case or accents: on a
    /// disk that tells no case apart both are one file. Unless the Mac holds one with that very name.
    fn call_each_by_one_name(&mut self, history: &HeldHistory) {
        let now = self.written.iter().filter(|(_, bytes)| bytes.is_some());
        let now: Vec<&str> = now.map(|(path, _)| path.as_str()).collect();
        let mut others = history.other_spellings(&now);
        others.retain(|path| !self.mac.contains_key(path) && !self.listing.unknown(path));
        for path in others {
            self.written.entry(path).or_insert(None);
        }
    }

    /// The phone's files as they are now, what waits excepted.
    fn phone_texts(&self) -> Result<Vec<(String, Option<store::Bytes>)>, &'static str> {
        let waits = self.unsettled.iter().chain(&self.merged.waits);
        let waits = waits.map(String::as_str);
        self.said
            .iter()
            .filter(|(now, told)| !told.later && !covers(waits.clone(), now))
            .map(|(now, told)| Ok((now.clone(), self.inbox.of_state(told.state)?.1)))
            .collect()
    }

    /// Records what the sync took in, in the Mac's history, and tells the phone what the Mac holds now.
    fn record(mut self, history: Option<HeldHistory>) -> Result<Merged, &'static str> {
        let begin = self.begin;
        if let Some(history) = history {
            self.call_each_by_one_name(&history);
            let intake = store::Intake {
                base_commit: &begin.base_commit,
                snapshots: begin
                    .snapshots
                    .iter()
                    .map(|snapshot| taken_of(snapshot, &self.inbox))
                    .collect::<Result<_, _>>()?,
                phone_files: self.phone_texts()?,
                merged: std::mem::take(&mut self.written).into_iter().collect(),
                device: &begin.device,
            };
            stop::here(self.space);
            // The files are written and noted: the phone asks what was taken, and the next sync records it.
            self.merged.commit = store::record_intake(self.root, history, &intake).ok_or("busy")?;
        }
        self.ledger.recorded().noted("sync", "ledger-not-noted");
        self.merged.files = self
            .mac
            .into_iter()
            .map(|(path, Found { hash, size })| FileState {
                path,
                hash: Some(hash),
                size,
            })
            .collect();
        Ok(self.merged)
    }
}

fn found(bytes: &[u8]) -> Found {
    Found {
        hash: hash(bytes),
        size: bytes.len() as u64,
    }
}

fn moved(from: &str, to: &str) -> Agreed {
    Agreed::Moved {
        from: from.to_owned(),
        to: to.to_owned(),
    }
}

/// Says what both hold by the names the phone has until it renames a work's folder as the Mac did.
fn on_the_phone(agreed: &mut Agreed, renamed: &[(String, String)]) {
    let back = |path: &mut String| {
        if let Some(old) = renamed
            .iter()
            .find_map(|(was, now)| moved_path(path, now, was))
        {
            *path = old;
        }
    };
    match agreed {
        Agreed::Moved { from, to } => {
            back(from);
            back(to);
        }
        Agreed::Text { path, .. } | Agreed::Notes { path, .. } => back(path),
    }
}

/// Lets a test stop a sync before one of its writes, as when the app is killed there.
pub(crate) mod stop {
    use crate::store::Directory;

    #[cfg(test)]
    static AFTER: std::sync::Mutex<Vec<(std::path::PathBuf, usize)>> =
        std::sync::Mutex::new(Vec::new());

    /// Stops the side of a sync that writes below `root` before its write number `writes`, counting from 0.
    #[cfg(test)]
    pub(crate) fn before(root: &std::path::Path, writes: usize) {
        let mut after = AFTER
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        after.retain(|(stopped, _)| stopped != root);
        after.push((root.to_path_buf(), writes));
    }

    /// Lets the sides of `root` go on.
    #[cfg(test)]
    pub(crate) fn never(root: &std::path::Path) {
        let mut after = AFTER
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        after.retain(|(stopped, _)| stopped != root);
    }

    #[cfg(test)]
    pub(crate) fn here(space: &Directory) {
        let mut after = AFTER
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(at) = after.iter().position(|(root, _)| root == space.path()) else {
            return;
        };
        if after[at].1 > 0 {
            after[at].1 -= 1;
            return;
        }
        after.remove(at);
        drop(after);
        std::panic::resume_unwind(Box::new("stopped"));
    }

    #[cfg(not(test))]
    pub(crate) fn here(_space: &Directory) {}
}
