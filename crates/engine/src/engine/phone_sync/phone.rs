//! The phone's side of a sync once the Mac answered. It first remembers what both hold because of the answer, then takes its files
//! to their new places, writes what the Mac has and removes what it has not, noting each thing before and after, so that a sync cut
//! anywhere leaves the phone knowing what it holds. A file that is not what both last held was changed by her meanwhile, and stays.

use crate::trouble_log::Heeded;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::super::Engine;
use super::landing::NotDone;
use super::mac::stop;
use super::{Outgoing, SyncError, SyncProgress, SyncStage, failed, fetch, fetch_base, stage};
use crate::hub::{ClientError, Identity, MacTarget, Session};
use crate::store::{self, Directory, Ledger, PhoneBase, Planned};
use crate::sync::{
    Agreed, Call, FileState, LeftOut, Listing, Merged, Moved, Place, Places, Reply, Spelling,
    covers, gone, is_hash, left_its_place, list, moved_path, read_one, spelling, travels,
};

/// The sync whose end the phone has not heard yet.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct Offer {
    pub(super) id: String,
    /// The versions it sent.
    pub(super) snapshots: Vec<String>,
    /// The texts are settled, and only the notes are not.
    pub(super) merged: bool,
}

pub(super) fn offer(root: &Path) -> Option<Offer> {
    serde_json::from_slice::<Offer>(&store::phone_file(root, store::OFFER))
        .ok()
        .filter(|offer| !offer.id.is_empty())
}

fn set_offer(root: &Path, offer: &Offer) -> Result<(), SyncError> {
    let bytes = serde_json::to_vec(offer).map_err(failed)?;
    store::set_phone_file(root, store::OFFER, &bytes).map_err(failed)
}

/// Remembers what this sync offers, before the Mac hears any of it.
pub(super) fn make_offer(root: &Path, outgoing: &Outgoing) -> Result<Offer, SyncError> {
    let offer = Offer {
        id: outgoing.begin.id.clone(),
        snapshots: outgoing.unsent.iter().map(|one| one.id.clone()).collect(),
        merged: false,
    };
    set_offer(root, &offer)?;
    Ok(offer)
}

impl Offer {
    /// The Mac took it all, and the phone keeps what both agreed: only the notes are to settle.
    fn was_taken(mut self, root: &Path) -> Result<(), SyncError> {
        store::mark_sent(root, &self.snapshots).map_err(failed)?;
        self.merged = true;
        set_offer(root, &self)
    }
}

/// The last sync is settled to its end.
pub(crate) fn forget_offer(root: &Path) -> Result<(), SyncError> {
    set_offer(root, &Offer::default())
}

/// What the last sync left out or left waiting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Left {
    /// What the Mac left out of it.
    pub(super) on_the_mac: Vec<LeftOut>,
    /// What the phone did not write.
    pub(super) here: Vec<LeftOut>,
    /// The hash of each file that stays beside another it could be.
    pub(super) twice: BTreeMap<String, Option<String>>,
}

pub(super) fn left(root: &Path) -> Left {
    serde_json::from_slice(&store::phone_file(root, store::LEFT_OUT)).unwrap_or_default()
}

fn set_left(root: &Path, left: &Left) -> Result<(), SyncError> {
    let bytes = serde_json::to_vec(left).map_err(failed)?;
    store::set_phone_file(root, store::LEFT_OUT, &bytes).map_err(failed)
}

impl Left {
    /// Remembers what each of the files that stay beside another they could be says now.
    fn see_twice(&mut self, space: &Directory, merged: &Merged, places: Places<'_>) {
        let twice = merged
            .left
            .iter()
            .filter(|out| out.reason == LeftOut::TWICE);
        let twice = twice.map(|out| places.on_phone(&out.path));
        self.twice.extend(twice.map(|path| {
            let holds = store::holds(space, &path);
            (path, holds)
        }));
    }
}

impl Engine {
    /// Counts in the phone's base what both hold, and takes what the phone keeps about a file to where the file is now.
    pub(super) fn agree(&self, root: &Path, base: &mut PhoneBase, agreed: Vec<Agreed>) {
        for one in agreed {
            let places = Places(&base.places);
            match &one {
                Agreed::Moved { from, to } => {
                    let (from, to) = places.kept_by(from, to);
                    self.keep_with(root, &from, &to);
                }
                Agreed::Notes { path, notes } => {
                    self.agree_on_notes(root, &places.on_phone(path), notes);
                }
                Agreed::Text { .. } => {}
            }
            base.settle(one);
        }
    }

    /// What the phone keeps by a file's path (what it agreed of its notes, what waits for her, what waits for the Mac's record) goes by
    /// the path it has now. A part another app moved left its notes behind: they go with it.
    pub(super) fn keep_with(&self, root: &Path, from: &str, to: &str) {
        let (mut held, mut touched) = (store::held(root), false);
        for item in &mut held {
            if let Some(path) = moved_path(&item.path, from, to) {
                (item.path, touched) = (path, true);
            }
        }
        if touched {
            store::set_held(root, &held).noted("sync", "held-not-saved");
        }
        Self::notes_go_by(root, from, to);
        Self::records_go_by(root, from, to);
        if let Ok(space) = Directory::open(root)
            && spelling(&space, from) != Spelling::Exact
            && spelling(&space, to) == Spelling::Exact
        {
            self.bring_notes(&space, from, to);
        }
    }

    /// Settles a sync that was cut, if one was, before anything else is said: from then on both start from what they hold. The channel
    /// stays open.
    pub(super) async fn after_a_cut(
        &self,
        root: &Path,
        (identity, target): (&Identity, &MacTarget),
    ) -> Result<Option<Session>, SyncError> {
        let Some(last) = offer(root) else {
            return Ok(None);
        };
        let mut session = self.session(identity, target).await?;
        self.settle_last(root, &mut session, &last).await?;
        Ok(Some(session))
    }

    /// Asks the Mac what it took of a sync whose end the phone never heard, so that both start again from what they hold.
    async fn settle_last(
        &self,
        root: &Path,
        session: &mut Session,
        last: &Offer,
    ) -> Result<(), SyncError> {
        let call = Call::Took {
            id: last.id.clone(),
            base: store::phone_base(root).commit,
        };
        let (agreed, recorded) = match session.call(call).await? {
            Reply::Took { agreed, recorded } => (agreed, recorded),
            Reply::Refused { reason } => return Err(SyncError::Refused(reason)),
            _ => return Err(SyncError::Link(ClientError::Protocol)),
        };
        let agreed = agreed
            .into_iter()
            .filter(|one| !last.merged || matches!(one, Agreed::Notes { .. }))
            .collect();
        let mut base = store::phone_base(root);
        self.agree(root, &mut base, agreed);
        store::set_phone_base(root, &base).map_err(failed)?;
        if recorded {
            store::mark_sent(root, &last.snapshots).map_err(failed)?;
        }
        set_offer(root, &Offer::default())
    }
}

/// What the phone holds and what both last held, with what still waits to be moved.
pub(super) fn holds(space: &Directory, root: &Path) -> std::io::Result<(PhoneBase, Listing)> {
    let mut base = store::phone_base(root);
    let places = Places(&base.places);
    let there: Vec<String> = base
        .files
        .keys()
        .map(|path| places.of_known(path))
        .collect();
    let mut listing = list(space, base.files.keys().chain(&there))?;
    base.places = places.that_stand(|path| {
        let mut files = listing.files.keys();
        listing.unknown(path) || files.any(|file| covers([path], file))
    });
    // A new file at the old name of one that waits to be moved goes once that one has left it on the Mac too.
    let places = Places(&base.places);
    let taken = |path: &&String| places.of_phone(path) == **path && places.of_known(path) != **path;
    for path in listing
        .files
        .keys()
        .filter(taken)
        .cloned()
        .collect::<Vec<_>>()
    {
        listing.files.remove(&path);
        listing.left.push(LeftOut::new(&path, LeftOut::SAME_NAME));
    }
    Ok((base, listing))
}

/// The files of the phone that differ from what both last held, new, changed or gone, as the Mac is told them. What the phone could
/// not read, or does not send, is not among them.
pub(super) fn changed_files(
    space: &Directory,
    base: &PhoneBase,
    listing: &Listing,
) -> Vec<FileState> {
    let places = Places(&base.places);
    let mut changed: Vec<FileState> = listing
        .files
        .iter()
        .map(|(path, found)| (places.of_phone(path), found))
        .filter(|(path, found)| base.files.get(path) != Some(&found.hash))
        .map(|(path, found)| FileState {
            path,
            hash: Some(found.hash.clone()),
            size: found.size,
        })
        .collect();
    let gone = |path: &&String| {
        let at = places.of_known(path);
        !listing.files.contains_key(&at)
            && !listing.unknown(&at)
            && left_its_place(space, &listing.files, &at)
    };
    changed.extend(base.files.keys().filter(gone).map(|path| FileState {
        path: path.clone(),
        hash: None,
        size: 0,
    }));
    changed
}

/// The phone's side of a sync while it does what the Mac's answer asks.
pub(super) struct Landing<'a> {
    engine: &'a Engine,
    root: &'a Path,
    space: &'a Directory,
    /// The phone's files when the sync began, by their names as they are written.
    listing: &'a Listing,
    base: PhoneBase,
    /// The files that changed here and are in no part of this round: what the last one said of them still stands.
    apart: BTreeSet<String>,
    waits: Vec<String>,
    here: Vec<LeftOut>,
    pub(super) received: u32,
    pub(super) removed: u32,
}

impl<'a> Landing<'a> {
    /// Remembers what both hold because of the answer. From here on the phone knows it, whatever happens to the rest.
    pub(super) fn start(
        engine: &'a Engine,
        (root, space): (&'a Path, &'a Directory),
        (outgoing, offer): (&'a Outgoing, Offer),
        merged: &Merged,
    ) -> Result<Self, SyncError> {
        // Before anything the Mac sends is written, so that a sync cut in the middle goes on with this space and no other.
        engine
            .link_space(root, merged.space.as_deref())
            .map_err(failed)?;
        let mut base = PhoneBase {
            commit: merged.commit.clone(),
            files: outgoing.begin.base.clone(),
            places: waiting_places(merged),
        };
        engine.agree(root, &mut base, merged.agreed.clone());
        store::set_phone_base(root, &base).map_err(failed)?;
        for (was, now) in Places(&base.places).renamed_on_phone() {
            engine.keep_with(root, &was, &now);
        }
        offer.was_taken(root)?;
        let conflicts = merged.conflicts.iter().map(|conflict| &conflict.path);
        Ok(Self {
            engine,
            root,
            space,
            listing: &outgoing.listing,
            base,
            apart: outgoing.apart.clone(),
            waits: merged.waits.iter().chain(conflicts).cloned().collect(),
            here: Vec::new(),
            received: 0,
            removed: 0,
        })
    }

    async fn all(
        &mut self,
        session: &mut Session,
        merged: &Merged,
        progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<(), SyncError> {
        // The works' folders first: the files in them are told by the names those have on the Mac.
        let (folders, files): (Vec<&Moved>, Vec<&Moved>) = merged
            .moved
            .iter()
            .filter(|one| all_travel([&one.was, &one.from, &one.to]))
            .partition(|one| !one.was.contains('/'));
        self.move_all(&folders)?;
        self.move_all(&files)?;
        self.receive(session, merged, progress).await?;
        self.finish(session, merged).await
    }

    fn waits(&self, path: &str) -> bool {
        covers(self.waits.iter().map(String::as_str), path)
    }

    /// Counts what both hold, and goes on knowing by its name what is in no part of this round.
    fn agree(&mut self, agreed: Vec<Agreed>) {
        for one in &agreed {
            if let Agreed::Moved { from, to } = one {
                let now = |path: String| moved_path(&path, from, to).unwrap_or(path);
                self.apart = std::mem::take(&mut self.apart)
                    .into_iter()
                    .map(now)
                    .collect();
            }
        }
        self.engine.agree(self.root, &mut self.base, agreed);
    }

    /// Leaves a file as it is, and says why. A disk that takes nothing more ends the sync.
    fn leave(&mut self, path: &str, not_done: NotDone) -> Result<(), SyncError> {
        match not_done {
            NotDone::Failed(error) => Err(failed(error)),
            NotDone::Waits(reason) => {
                self.here.push(LeftOut::new(path, reason));
                Ok(())
            }
        }
    }

    /// Remembers what both hold and what is about to be done over it.
    fn plan<'p>(&self, plan: impl Iterator<Item = &'p Planned>) -> Result<Ledger, SyncError> {
        let mut ledger = store::set_base_and_note(self.root, &self.base).map_err(failed)?;
        ledger.plan(plan).map_err(failed)?;
        Ok(ledger)
    }

    /// Takes the phone's files, or its works' folders, to the places they have on the Mac. One that cannot go now stays where it is,
    /// and the base goes on saying where each side has it.
    fn move_all(&mut self, moved: &[&Moved]) -> Result<(), SyncError> {
        if moved.is_empty() {
            return Ok(());
        }
        let places = Places(&self.base.places);
        let plan: Vec<(String, Planned)> = moved
            .iter()
            .map(|one| {
                let folder = !one.was.contains('/');
                let [from, at] = [&one.from, &one.to].map(|path| match folder {
                    true => path.clone(),
                    false => places.in_phone_folder(path),
                });
                let [was, to] = [&one.was, &one.to].map(|path| match folder {
                    true => path.clone(),
                    false => places.in_known_folder(path),
                });
                let planned = Planned {
                    at,
                    before: None,
                    after: store::holds(self.space, &from),
                    agreed: vec![Agreed::Moved { from: was, to }],
                };
                (from, planned)
            })
            .collect();
        let mut ledger = self.plan(plan.iter().map(|(_, planned)| planned))?;
        for (number, (from, planned)) in plan.into_iter().enumerate() {
            stop::here(self.space);
            let done = self.engine.take_to(self.space, &from, &planned.at);
            ledger.note(number, done.is_ok()).map_err(failed)?;
            if let Err(not_done) = done {
                self.leave(&from, not_done)?;
                continue;
            }
            self.received += 1;
            self.engine.arrived();
            self.engine.note_moved(self.space, &from, &planned.at);
            self.engine.keep_with(self.root, &from, &planned.at);
            self.agree(planned.agreed);
        }
        Ok(())
    }

    /// Writes what the Mac has and removes what it has not.
    async fn receive(
        &mut self,
        session: &mut Session,
        merged: &Merged,
        progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<(), SyncError> {
        let mut plan = self.plan_writes(merged);
        let written = plan.len();
        plan.extend(self.plan_removals(merged));
        let mut ledger = self.plan(plan.iter().map(|due| &due.planned))?;
        let total = u32::try_from(written).unwrap_or(u32::MAX);
        for (number, due) in plan.into_iter().enumerate() {
            if number < written {
                progress(SyncProgress {
                    stage: SyncStage::Receiving,
                    done: u32::try_from(number).unwrap_or(u32::MAX),
                    total,
                });
            }
            let before = self.space.read(Path::new(&due.planned.at)).ok();
            let done = self.one(session, &due).await?;
            ledger.note(number, done.is_ok()).map_err(failed)?;
            match done {
                Ok(()) => {
                    self.received += u32::from(due.planned.after.is_some());
                    self.removed += u32::from(due.planned.after.is_none());
                    self.engine.arrived();
                    self.engine
                        .note_arrival(self.space, &due.planned.at, before);
                    self.agree(due.planned.agreed);
                }
                Err(not_done) => self.leave(&due.planned.at, not_done)?,
            }
        }
        Ok(())
    }

    /// The Mac's files the phone does not hold and she did not change since the sync began.
    fn plan_writes(&mut self, merged: &Merged) -> Vec<Due> {
        let mut plan = Vec::new();
        for state in &merged.files {
            let wanted = state.hash.as_ref().filter(|hash| is_hash(hash));
            if let Some(wanted) = wanted
                && travels(&state.path)
                && !self.waits(&state.path)
            {
                plan.extend(self.plan_write(&state.path, wanted));
            }
        }
        plan
    }

    fn plan_write(&mut self, mac: &str, wanted: &str) -> Option<Due> {
        let places = Places(&self.base.places);
        let (at, known) = (places.on_phone(mac), places.known(mac));
        let held = self.base.files.get(&known);
        if held.is_some_and(|held| held == wanted) {
            // Nothing new on the Mac: what is not so on the phone she changed there.
            return None;
        }
        // A file the phone cannot read is not one it may write over; its own list says why.
        let here = read_one(self.space, &at).ok()?.map(|found| found.hash);
        if here.as_deref() == Some(wanted) && self.is_written_so(&at) {
            self.base.files.insert(known, wanted.to_owned());
        } else if here.as_ref() == held {
            let planned = planned(&at, &known, here, Some(wanted.to_owned()));
            let mac = mac.to_owned();
            return Some(Due { planned, mac });
        } else if here.is_some() && held.is_none() {
            // Another file has the name, made here since, or written in another case.
            self.here.extend(self.same_name(&at));
        }
        None
    }

    fn is_written_so(&self, path: &str) -> bool {
        self.listing.files.contains_key(path) || spelling(self.space, path) == Spelling::Exact
    }

    fn same_name(&self, path: &str) -> Option<LeftOut> {
        (spelling(self.space, path) == Spelling::Other)
            .then(|| LeftOut::new(path, LeftOut::SAME_NAME))
    }

    /// What both held and the Mac no longer has, when nobody here changed it.
    fn plan_removals(&mut self, merged: &Merged) -> Vec<Due> {
        let there: BTreeSet<&str> = merged
            .files
            .iter()
            .map(|state| state.path.as_str())
            .collect();
        let mut plan = Vec::new();
        for (known, old) in self.base.files.clone() {
            let places = Places(&self.base.places);
            let (mac, at) = (places.on_mac(&known), places.of_known(&known));
            if there.contains(mac.as_str()) || self.waits(&mac) {
                continue;
            }
            match read_one(self.space, &at) {
                Ok(Some(found)) if found.hash == old => {
                    let planned = planned(&at, &known, Some(old), None);
                    plan.push(Due { planned, mac });
                }
                Ok(None) if gone(self.space, &at) => {
                    self.base.files.remove(&known);
                }
                _ => {}
            }
        }
        plan
    }

    /// Does one thing: what cannot be done now waits for the next sync, and only a lost connection ends this one.
    async fn one(
        &self,
        session: &mut Session,
        Due { planned, mac }: &Due,
    ) -> Result<Result<(), NotDone>, SyncError> {
        let before = planned.before.as_deref();
        let bytes = match &planned.after {
            None => None,
            Some(wanted) => match fetch(session, mac, wanted).await {
                Ok(bytes) => Some(bytes),
                Err(SyncError::Changed) => return Ok(Err(NotDone::Waits(LeftOut::AGAIN))),
                Err(error) => return Err(error),
            },
        };
        stop::here(self.space);
        Ok(match bytes {
            Some(bytes) => self.engine.land(self.space, &planned.at, before, &bytes),
            None => self
                .engine
                .take_away(self.space, &planned.at, before.unwrap_or_default()),
        })
    }

    /// Keeps what each side says of the texts that wait for her, and remembers what the phone holds once all is done.
    async fn finish(&mut self, session: &mut Session, merged: &Merged) -> Result<(), SyncError> {
        store::set_phone_base(self.root, &self.base).map_err(failed)?;
        let mut held = store::held(self.root);
        let before = held.clone();
        let places = Places(&self.base.places);
        held.retain(|item| self.apart.contains(&places.of_phone(&item.path)));
        for conflict in &merged.conflicts {
            match hold(self.root, session, conflict).await {
                Ok(mut one) => {
                    one.path = places.on_phone(&one.path);
                    held.push(one);
                }
                // The Mac's text is another one by now: the next sync tells.
                Err(SyncError::Changed) => {}
                Err(error) => return Err(error),
            }
        }
        store::set_held(self.root, &held).map_err(failed)?;
        if held != before {
            self.engine.arrived();
        }
        Ok(())
    }
}

/// Something to write or to remove on the phone, and the name the Mac has for it.
struct Due {
    planned: Planned,
    mac: String,
}

fn planned(at: &str, known: &str, before: Option<String>, after: Option<String>) -> Planned {
    Planned {
        at: at.to_owned(),
        before,
        after: after.clone(),
        agreed: vec![Agreed::Text {
            path: known.to_owned(),
            hash: after,
        }],
    }
}

fn all_travel<const N: usize>(paths: [&String; N]) -> bool {
    paths.iter().all(|path| travels(path))
}

/// What waits to be moved once the Mac answered: what it could not move, and what the phone has not moved yet.
fn waiting_places(merged: &Merged) -> Vec<Place> {
    let of_the_phone = merged.moved.iter().map(|one| Place {
        was: one.was.clone(),
        phone: one.from.clone(),
        mac: one.to.clone(),
    });
    let places = merged.places.iter().cloned().chain(of_the_phone);
    places
        .filter(|place| all_travel([&place.was, &place.phone, &place.mac]))
        .collect()
}

/// Keeps beside the note of a text that waits the Mac's version and the one both started from.
async fn hold(
    root: &Path,
    session: &mut Session,
    conflict: &crate::sync::Conflict,
) -> Result<store::Held, SyncError> {
    if !travels(&conflict.path) {
        return Err(SyncError::Changed);
    }
    if let Some(mac) = conflict.mac_hash.as_deref().filter(|hash| is_hash(hash)) {
        let bytes = fetch(session, &conflict.path, mac).await?;
        store::keep_text(root, mac, &bytes).map_err(failed)?;
    }
    let mut base_hash = conflict.base_hash.clone().filter(|hash| is_hash(hash));
    if let Some(base) = &base_hash {
        match fetch_base(session, &conflict.path, base).await {
            Ok(bytes) => store::keep_text(root, base, &bytes).map_err(failed)?,
            Err(SyncError::Changed) => base_hash = None,
            Err(error) => return Err(error),
        }
    }
    Ok(store::Held {
        path: conflict.path.clone(),
        mac_hash: conflict.mac_hash.clone(),
        base_hash,
        binary: conflict.binary,
    })
}

/// Joins what the last sync said with what this one says: that a file stays beside another it could be, while it is there as it was;
/// and anything of the files that are in no part of this one.
fn still_left(landing: &Landing<'_>, last: &Left, merged: &Merged) -> Left {
    let (space, places) = (landing.space, Places(&landing.base.places));
    let stands = |out: &&LeftOut| landing.apart.contains(&places.of_phone(&out.path));
    let by_her_name = |out: &LeftOut| LeftOut::new(&places.on_phone(&out.path), &out.reason);
    let mut left = Left {
        on_the_mac: merged
            .left
            .iter()
            .filter(|out| out.reason != LeftOut::TWICE)
            .map(by_her_name)
            .chain(last.on_the_mac.iter().filter(stands).cloned())
            .collect(),
        here: last.here.iter().filter(stands).cloned().collect(),
        twice: last
            .twice
            .iter()
            .filter(|(path, was)| was.is_some() && store::holds(space, path) == **was)
            .map(|(path, was)| (path.clone(), was.clone()))
            .collect(),
    };
    left.see_twice(space, merged, places);
    left
}

/// Does what the Mac's answer asks of the phone, and keeps what of it did not travel for her to see.
pub(super) async fn apply(
    landing: &mut Landing<'_>,
    session: &mut Session,
    merged: &Merged,
    progress: &(dyn Fn(SyncProgress) + Sync),
) -> Result<Left, SyncError> {
    stage(progress, SyncStage::Merging);
    let (root, space) = (landing.root, landing.space);
    let mut left = still_left(landing, &left(root), merged);
    let stood = left.here.clone();
    set_left(root, &left)?;
    let done = landing.all(session, merged, progress).await;
    left.here = stood;
    left.here.extend(landing.here.iter().cloned());
    left.see_twice(space, merged, Places(&landing.base.places));
    set_left(root, &left)?;
    done.map(|()| left)
}
