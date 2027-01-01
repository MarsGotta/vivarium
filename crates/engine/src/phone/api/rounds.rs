//! Keeping the author space of a phone and its Mac the same: the Mac's half (`serve_sync`, which takes a phone's changes in and
//! merges them) and the phone's half (`sync_with_mac`, which sends its own and writes what the Mac sends back), and the
//! author's choice in a text both changed.
//!
//! Everything either side is told is checked before it is used: a path must be made of plain names (`rounds::travels`) and is only
//! ever joined to the space through a `store::Directory`, which opens each component without following links; a hash must be a
//! SHA-256; sizes and counts are bounded. Every write goes through the store, a file at a time, over the bytes it was based on.
//!
//! The pieces: `matching` finds which file of one side is which of the other's, `deciding` what the Mac does about each, `mac` does it,
//! `phone` does what the answer asks of the phone, `writes` is every write of either, and `passages` the texts that wait for her.

mod batches;
mod deciding;
mod mac;
mod passages;
mod phone;
mod start_over;
mod writes;

#[cfg(test)]
pub(crate) use mac::stop;
pub(crate) use phone::forget_offer;
pub use start_over::{Leaving, StartedOver};

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use passages::Waiting;
use phone::Landing;
use serde::Serialize;
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::random;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::link::{ClientError, Identity, MacTarget, Session};
use crate::phone::notes::{self, NoteConflict};
use crate::phone::rounds::inbox::{
    check, inbox_file, open_upload, piece_from, piece_of, read_kept, stored, sweep, take_piece,
    within_room,
};
use crate::phone::rounds::phone::{Left, changed_files};
use crate::phone::rounds::told::{
    LeftView, SyncChoice, SyncError, SyncProgress, SyncReport, SyncStage, count, failed, stage,
    take_held,
};
use crate::phone::rounds::transfer::{Outgoing, negotiate, snapshots_of};
use crate::phone::rounds::{
    Begin, Call, Hunk, LeftOut, Listing, MAX_INBOX, MAX_PARTS, Merged, Reply, SyncContext, relative,
};
use crate::store::places::Places;
use crate::store::{self, Directory, Moment, hash};
use crate::writing::event::WritingEvent;

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Answers one step of a phone's sync.
    #[must_use]
    pub(crate) fn serve_sync(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        // The first sync of a phone that knows no id yet sends its files before the Mac can tell it: they wait in the Mac's inbox.
        let asks_itself = match call {
            Call::Put { .. } => context.space.is_none(),
            _ => matches!(call, Call::Sync { .. } | Call::Took { .. }),
        };
        let here = (!asks_itself).then(|| self.about_this_space(context.space));
        let _here = match here.transpose() {
            Ok(held) => held,
            Err(reason) => return Reply::refused(reason),
        };
        match call {
            Call::Sync { begin } => self.take_in(context, &begin),
            Call::Put {
                hash,
                offset,
                total,
                data,
            } => put(
                context.inbox,
                &hash,
                offset,
                total,
                &data,
                (MAX_INBOX, MAX_PARTS),
            ),
            Call::Read { path, offset, base } => match base {
                Some(hash) => read_kept(context.inbox, &path, &hash, offset),
                None => self.read_for_phone(&path, offset),
            },
            Call::Took { id, base } => self.tell_what_was_taken(context, &id, &base),
            Call::NoteDigests => self.serve_note_digests(),
            Call::Notes { part } => self.serve_notes(context, part),
            Call::Trash { folder } => self.trash_for_phone(&folder),
        }
    }

    fn read_for_phone(&self, path: &str, offset: u64) -> Reply {
        let (Some(relative), Ok(root)) = (relative(path), self.root()) else {
            return Reply::refused("path");
        };
        let Ok(space) = Directory::open(&root) else {
            return Reply::refused("noSpace");
        };
        let Ok(file) = space.open_regular(&relative) else {
            return Reply::refused("path");
        };
        piece_from(&file, path, offset)
    }

    /// Takes a phone's changes in: what the Mac lacks is asked for; when it has everything, it merges.
    fn take_in(&self, context: &SyncContext<'_>, begin: &Begin) -> Reply {
        if let Err(reason) = check(begin) {
            return Reply::refused(reason);
        }
        let (_here, id) = match self.met_in_this_space(context.space, begin) {
            Ok(met) => met,
            Err(reason) => return Reply::refused(reason),
        };
        let Ok(root) = self.root() else {
            return Reply::refused("noSpace");
        };
        let needed: BTreeSet<&str> = begin
            .changed
            .iter()
            .chain(begin.snapshots.iter().flat_map(|snapshot| &snapshot.files))
            .filter_map(|state| state.hash.as_deref())
            .collect();
        let missing: Vec<String> = needed
            .iter()
            .filter(|hash| !inbox_file(context.inbox, hash).is_file())
            .map(|hash| (*hash).to_owned())
            .collect();
        if !missing.is_empty() {
            return Reply::Missing { hashes: missing };
        }
        if let Err(reason) = within_room(context.inbox, begin, &needed) {
            return Reply::refused(reason);
        }
        match self.merge_in(context, &root, begin) {
            Ok(mut merged) => {
                merged.space = Some(id);
                let merged = Box::new(merged);
                for hash in needed {
                    fs::remove_file(inbox_file(context.inbox, hash))
                        .noted("sync", "inbox-not-emptied");
                }
                self.tell(WritingEvent::VersionsChanged);
                Reply::Merged { merged }
            }
            Err(reason) => Reply::refused(reason),
        }
    }

    /// Joins what a phone brings, which the Mac has whole by now, with what the Mac holds.
    fn merge_in(
        &self,
        context: &SyncContext<'_>,
        root: &Path,
        begin: &Begin,
    ) -> Result<Merged, &'static str> {
        // What the author saved on the Mac and no version holds yet goes into one first, so that the Mac's own text is in its history
        // before anything merges with it.
        self.version(Moment::Now);
        let _one_at_a_time = lock(&self.recording);
        // A sync the phone gave up is not taken in after it asked what was taken of it.
        if crate::phone::rounds::mac::last_sync(context).is_some_and(|last| last.is_of(&begin.id)) {
            return Err("bad");
        }
        let space = Directory::open(root).map_err(|_| "noSpace")?;
        self.settle_files(&space);
        let came: Vec<_> = begin
            .changed
            .iter()
            .filter_map(|state| {
                let bytes = fs::read(inbox_file(context.inbox, state.hash.as_deref()?)).ok()?;
                Some((state.path.as_str(), bytes))
            })
            .collect();
        self.keep_before_arrival(root, came.iter().map(|(path, bytes)| (*path, &bytes[..])));
        // Before anything is written: a text the history does not hold is one no later sync could join.
        let history = store::hold_history(root).ok_or("busy")?;
        mac::merge(self, (root, &space), context, begin, history)
    }

    /// Says what the Mac took of a sync that was cut. From here on that sync is over: one that arrives late is refused.
    fn tell_what_was_taken(&self, context: &SyncContext<'_>, id: &str, base: &str) -> Reply {
        let _stays_open = self.keep_space_open();
        let _one_at_a_time = lock(&self.recording);
        let last = crate::phone::rounds::mac::last_sync(context).filter(|last| last.is_of(id));
        // A phone whose first sync was cut never heard the id of the space: the Mac noted in which one it took it.
        let noted_in = last.as_ref().and_then(|last| last.space.as_deref());
        if let Err(reason) = self.is_this_space(context.space.or(noted_in), base) {
            return Reply::refused(reason);
        }
        let Some(space) = self
            .root()
            .ok()
            .and_then(|root| Directory::open(&root).ok())
        else {
            return Reply::refused("noSpace");
        };
        if id.is_empty() || id.len() > 64 || base.len() > 64 {
            return Reply::refused("bad");
        }
        self.settle_files(&space);
        match last {
            Some(last) => Reply::Took {
                recorded: last.recorded,
                agreed: last.agreed(|planned| {
                    self.notes_landed(planned)
                        .unwrap_or_else(|| store::landed(&space, planned))
                }),
            },
            None if crate::phone::rounds::mac::start_note(context, id, self.space_id())
                .is_some() =>
            {
                Reply::Took {
                    recorded: false,
                    agreed: Vec::new(),
                }
            }
            None => Reply::refused("busy"),
        }
    }
}

/// What each half-received file declared it would be, by its place in the inbox: the room the Mac has promised it. One lock
/// serves every upload, so that uploads started together cannot each find the room free.
fn promised() -> &'static std::sync::Mutex<BTreeMap<PathBuf, u64>> {
    static PROMISED: std::sync::OnceLock<std::sync::Mutex<BTreeMap<PathBuf, u64>>> =
        std::sync::OnceLock::new();
    PROMISED.get_or_init(std::sync::Mutex::default)
}

/// Keeps a piece of a file the phone sent, until the whole of it is there and is what its hash says.
fn put(inbox: &Path, hash: &str, offset: u64, total: u64, data: &str, caps: (u64, usize)) -> Reply {
    let Some(bytes) = piece_of(hash, offset, total, data) else {
        return Reply::refused("bad");
    };
    if fs::create_dir_all(inbox).is_err() {
        return Reply::refused("bad");
    }
    let mut room = promised()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    sweep(inbox);
    room.retain(|part, _| part.is_file());
    let whole = inbox_file(inbox, hash);
    if whole.is_file() {
        return stored(hash, total);
    }
    let part = inbox.join(format!("{hash}.part"));
    let have = fs::metadata(&part).map_or(0, |meta| meta.len());
    if let Err(reply) = open_upload(inbox, &part, total, caps, &mut room) {
        return reply;
    }
    if offset != have {
        // The phone starts again from what the Mac holds.
        return stored(hash, have);
    }
    take_piece((&part, &whole), hash, &bytes, (have, total), &mut room)
}

// ---------------------------------------------------------------------------------------------------------------------
// The phone
// ---------------------------------------------------------------------------------------------------------------------

/// What the phone holds that the Mac does not, and what waits for the author.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SyncState {
    /// Files that differ from what the Mac last sent.
    pub files: u32,
    /// Versions the Mac has not recorded.
    pub snapshots: u32,
    /// Whether the phone has met the Mac, and no sync with it was left half done.
    pub based: bool,
    /// The texts both sides changed, for the author to choose.
    pub conflicts: Vec<ConflictView>,
    /// Whether a list of what waits for her choice cannot be read: what it holds is neither shown nor written over.
    pub choices_unread: bool,
    /// What does not travel, or waits for another sync, each with its reason.
    pub left: Vec<LeftView>,
}

/// A text both sides changed, as the sheet shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConflictView {
    /// The file's path in the space.
    pub path: String,
    /// Whether it is no text: only one side can be kept whole.
    pub binary: bool,
    /// The passages that differ.
    pub hunks: Vec<Hunk>,
    /// Whether the phone holds the Mac's text to put in place of its own.
    pub has_mac: bool,
    /// What tells these passages from any others: her choice carries it, and settles nothing else.
    pub stamp: String,
    /// For a note of the part both sides changed, her version and the Mac's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub note: Option<NoteConflict>,
}

impl Engine {
    pub(crate) fn phone_root(&self) -> Result<PathBuf, EngineError> {
        if !self.phone {
            return Err(EngineError::Invalid("not a phone".to_owned()));
        }
        self.root()
    }

    /// What differs from the Mac's last state, and what waits for a choice.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn sync_state(&self) -> Result<SyncState, EngineError> {
        let root = self.phone_root()?;
        let space = Directory::open(&root).map_err(|e| EngineError::Io(e.to_string()))?;
        let (base, listing) = crate::phone::rounds::phone::holds(&space, &root)
            .map_err(|e| EngineError::Io(e.to_string()))?;
        let held = store::held(&root).noted("sync", "held-unreadable");
        let choices_unread = held.is_none() || notes::held(&root).is_err();
        let texts = held
            .unwrap_or_default()
            .into_iter()
            .filter_map(|held| Waiting::read(&root, &space, held))
            .filter(|waiting| !waiting.is_settled())
            .map(|waiting| waiting.view());
        let notes = self.note_conflicts(&root).into_iter();
        Ok(SyncState {
            files: count(changed_files(&space, &base, &listing).len()),
            snapshots: count(store::unsent(&root).len()),
            based: (!base.commit.is_empty() || !base.files.is_empty())
                && phone::offer(&root).is_none(),
            choices_unread,
            conflicts: texts
                .chain(notes.map(|(path, note)| ConflictView {
                    path,
                    binary: false,
                    hunks: Vec::new(),
                    has_mac: true,
                    stamp: note.stamp(),
                    note: Some(note),
                }))
                .collect(),
            left: left_views(&space, listing, crate::phone::rounds::phone::left(&root)),
        })
    }

    /// Settles a text both sides changed, in the passages both changed: hers stay, or the Mac's take their place. Everything else both
    /// wrote stays, whichever she chooses. Either way the phone now counts the Mac's text as the one it is based on, so that the choice
    /// travels at the next sync. `stamp` is the one of what she was shown (`ConflictView`): when either text changed since, nothing is
    /// settled and she is shown what there is now.
    ///
    /// # Errors
    /// When the app was not launched on a space, the text is not waiting or is not what she was shown, or it cannot be written;
    /// `Busy` while a sync runs, and then it is asked again when it ends.
    pub fn resolve_sync_conflict(
        &self,
        path: &str,
        choice: SyncChoice,
        stamp: &str,
    ) -> Result<(), EngineError> {
        let _no_sync = self.between_syncs()?;
        let root = self.phone_root()?;
        let space = Directory::open(&root).map_err(|e| EngineError::Io(e.to_string()))?;
        let (item, held) = take_held(&root, path)?;
        let mac_hash = item.mac_hash.clone();
        let (chosen, over) = Waiting::read(&root, &space, item)
            .and_then(|waiting| waiting.chosen(choice, stamp))
            .ok_or(EngineError::ExternalEditConflict)?;
        if hash(&chosen) != over {
            self.put_her_choice(&space, path, &over, &chosen)
                .map_err(|_| EngineError::ExternalEditConflict)?;
        }
        let mut base = store::phone_base(&root);
        let known = Places(&base.places).of_phone(path);
        match mac_hash {
            Some(mac) => base.files.insert(known, mac),
            None => base.files.remove(&known),
        };
        store::set_phone_base(&root, &base).map_err(|e| EngineError::SaveFailed(e.to_string()))?;
        store::set_held(&root, &held).map_err(|e| EngineError::Io(e.to_string()))
    }

    /// One round of `sync_with_mac`: sends what `rounds` lets go of what changed here, writes what the Mac sends back, and leaves what
    /// both changed for the author. The channel may drop at any point; what was written stays and the next sync goes on.
    async fn sync_round(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        progress: &(dyn Fn(SyncProgress) + Sync),
        rounds: &mut batches::Rounds,
    ) -> Result<SyncReport, SyncError> {
        let root = self.phone_root().map_err(failed)?;
        let space = Directory::open(&root).map_err(failed)?;
        self.settle_files(&space);
        stage(progress, SyncStage::Looking);
        // What the Mac took of a sync that was cut counts before the phone says what it brings.
        let heard = self.after_a_cut(&root, (identity, target)).await?;
        let outgoing = rounds.next(&root, outgoing(&root, &space, device)?);
        let mut session = self.session_after(heard, (identity, target)).await?;
        let offer = phone::make_offer(&root, &outgoing)?;
        let merged = negotiate(&mut session, (&root, &space), &outgoing, progress).await?;
        let mut landing = Landing::start(self, (&root, &space), (&outgoing, offer), &merged)?;
        let mut session = session.about(self.linked_space());
        let left = phone::apply(&mut landing, &mut session, &merged, progress).await?;
        let (notes, recorded) = self
            .after_merge(&root, &mut session, &outgoing.begin.id)
            .await;
        Ok(SyncReport {
            taken: merged.taken,
            received: landing.received,
            removed: landing.removed,
            conflicts: count(merged.conflicts.len()),
            left: count(left_views(&space, outgoing.listing, left).len()),
            first_copy: outgoing.first_copy,
            commit: merged.commit,
            recorded,
            notes,
        })
    }

    /// Goes on in the conversation that is open, or opens one.
    async fn session_after(
        &self,
        open: Option<Session>,
        (identity, target): (&Identity, &MacTarget),
    ) -> Result<Session, ClientError> {
        match open {
            Some(session) => Ok(session),
            None => self.session(identity, target).await,
        }
    }

    /// Opens a conversation with the Mac about the space this phone holds.
    pub(crate) async fn session(
        &self,
        identity: &Identity,
        target: &MacTarget,
    ) -> Result<Session, ClientError> {
        Ok(Session::open(identity, target)
            .await?
            .about(self.linked_space()))
    }
}

/// What does not travel: what the phone leaves out as it is now, and what the last sync left on either side.
fn left_views(space: &Directory, listing: Listing, last: Left) -> Vec<LeftView> {
    let mut views: Vec<LeftView> = Vec::new();
    let twice = last
        .twice
        .iter()
        .filter(|(path, was)| store::holds(space, path) == **was)
        .map(|(path, _)| LeftOut::new(path, LeftOut::TWICE));
    let here = listing.left.into_iter().chain(last.here).chain(twice);
    let told = here
        .map(|out| (out, false))
        .chain(last.on_the_mac.into_iter().map(|out| (out, true)));
    for (LeftOut { path, reason }, on_the_mac) in told {
        if !views.iter().any(|view| view.path == path) {
            views.push(LeftView {
                path,
                reason,
                on_the_mac,
            });
        }
    }
    views
}

/// What this phone says to the Mac: what changed here since the Mac's last state, and the versions the Mac lacks.
fn outgoing(root: &Path, space: &Directory, device: &str) -> Result<Outgoing, SyncError> {
    let (base, listing) = crate::phone::rounds::phone::holds(space, root).map_err(failed)?;
    let first_copy = base.commit.is_empty() && base.files.is_empty();
    let unsent = store::unsent(root);
    let begin = Begin {
        changed: changed_files(space, &base, &listing),
        later: Vec::new(),
        base_commit: base.commit,
        base: base.files,
        places: base.places,
        snapshots: snapshots_of(&unsent),
        device: device.to_owned(),
        id: random::token().map_err(failed)?,
    };
    Ok(Outgoing {
        begin,
        listing,
        apart: BTreeSet::new(),
        unsent,
        first_copy,
    })
}

#[cfg(test)]
mod caps {
    use super::*;
    use crate::base::base64::encode;
    use crate::phone::rounds::FileState;
    use crate::phone::rounds::inbox::{inbox_file, within_room};

    fn piece(hash: &str, total: u64, inbox: &Path, caps: (u64, usize)) -> Reply {
        put(inbox, hash, 0, total, &encode(b"x"), caps)
    }

    fn named(n: u32) -> String {
        hash(&n.to_be_bytes())
    }

    #[test]
    fn uploads_started_together_cannot_promise_more_than_the_inbox_holds()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let inbox = folder.path().to_path_buf();
        let accepted: usize = std::thread::scope(|scope| {
            let started: Vec<_> = (0..16)
                .map(|n| {
                    let inbox = inbox.clone();
                    scope.spawn(move || piece(&named(n), 40, &inbox, (100, 64)))
                })
                .collect();
            started
                .into_iter()
                .filter_map(|handle| handle.join().ok())
                .filter(|reply| matches!(reply, Reply::Stored { .. }))
                .count()
        });
        assert_eq!(accepted, 2, "100 bytes of room, 40 promised to each");
        Ok(())
    }

    #[test]
    fn an_append_past_the_declared_total_is_refused() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let id = named(1);
        let reply = put(folder.path(), &id, 0, 3, &encode(b"abcd"), (100, 4));
        assert_eq!(reply, Reply::refused("bad"));
        let second = put(folder.path(), &id, 0, 3, &encode(b"ab"), (100, 4));
        assert!(
            matches!(second, Reply::Stored { have: 2, .. }),
            "{second:?}"
        );
        // Declaring another size for the same file is refused too.
        assert_eq!(
            put(folder.path(), &id, 2, 9, &encode(b"c"), (100, 4)),
            Reply::refused("bad")
        );
        let again = put(folder.path(), &id, 0, 3, &encode(b"ab"), (100, 4));
        assert!(matches!(again, Reply::Stored { have: 2, .. }), "{again:?}");
        assert_eq!(
            put(folder.path(), &id, 2, 3, &encode(b"cd"), (100, 4)),
            Reply::refused("bad")
        );
        Ok(())
    }

    #[test]
    fn the_number_of_half_received_files_is_capped() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let replies: Vec<Reply> = (0..6)
            .map(|n| piece(&named(n), 10, folder.path(), (1_000, 3)))
            .collect();
        let accepted = replies
            .iter()
            .filter(|reply| matches!(reply, Reply::Stored { .. }))
            .count();
        assert_eq!(accepted, 3);
        assert_eq!(replies[5], Reply::refused("tooBig"));
        Ok(())
    }

    fn begin_naming(hash: &str, size: u64, times: usize) -> Begin {
        Begin {
            base_commit: String::new(),
            base: BTreeMap::new(),
            snapshots: Vec::new(),
            changed: (0..times)
                .map(|n| FileState {
                    path: format!("work/copy-{n}.md"),
                    hash: Some(hash.to_owned()),
                    size,
                })
                .collect(),
            later: Vec::new(),
            places: Vec::new(),
            device: "iPhone".to_owned(),
            id: "one".to_owned(),
        }
    }

    #[test]
    fn one_file_named_many_times_counts_once_for_memory_and_all_for_the_cap()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let bytes = vec![7_u8; 1024 * 1024];
        let id = hash(&bytes);
        fs::write(inbox_file(folder.path(), &id), &bytes)?;
        let needed: BTreeSet<&str> = [id.as_str()].into_iter().collect();
        let size = bytes.len() as u64;
        assert_eq!(
            within_room(folder.path(), &begin_naming(&id, size, 100), &needed),
            Ok(())
        );
        assert_eq!(
            within_room(folder.path(), &begin_naming(&id, size, 600), &needed),
            Err("tooBig")
        );
        // A declared size that is not the size of what arrived is refused.
        assert_eq!(
            within_room(folder.path(), &begin_naming(&id, size + 1, 1), &needed),
            Err("bad")
        );
        Ok(())
    }
}
