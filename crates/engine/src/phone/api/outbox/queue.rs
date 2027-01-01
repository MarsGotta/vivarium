//! What she asked of the editorial team while the Mac was away: the queue, and the steps that send it. What the Mac
//! answers is in `phone/api/host/ai.rs`.

use std::path::Path;
use std::sync::atomic::Ordering;

use crate::base::error::EngineError;
use crate::base::random;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::ai::{
    Flushed, FlushedOne, Names, QUEUED, Queued, Taken, guard, queue_to_write, read_queue, renamed,
    words_of, write_queue,
};
use crate::phone::host::ai::{AiCall, AiReply};
use crate::phone::link::{ClientError, Identity, MacTarget, Session};
use crate::phone::rounds::told::{SyncError, SyncProgress};
use crate::phone::space::OTHER_SPACE;
use crate::team::chat::ChatRequest;
use crate::team::drafts::{Anchor as DraftAnchor, DraftAction};
use crate::team::payload::ReviewSelection;
use crate::writing::open_part::Open;

fn unwritten(error: impl std::fmt::Display) -> SyncError {
    SyncError::Failed(error.to_string())
}

impl Engine {
    fn phone_queue_root(&self) -> Result<std::path::PathBuf, EngineError> {
        if !self.phone {
            return Err(EngineError::Invalid("not a phone".to_owned()));
        }
        self.root()
    }

    /// What waits for the Mac's team, oldest first.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn ai_queue(&self) -> Result<Vec<Queued>, EngineError> {
        let root = self.phone_queue_root()?;
        let _one = guard(&self.outbox.queue);
        // The screen that shows what waits opens over a list that cannot be read; nothing is queued over it.
        let queue = read_queue(&root).noted("device", "requests-unreadable");
        Ok(queue.unwrap_or_default())
    }

    /// What waits for a part, or a work, that is at another place by now asks the Mac about it there, and is seen over it.
    pub(in crate::phone::api) fn requests_go_by(&self, root: &Path, from: &str, to: &str) {
        let _one = guard(&self.outbox.queue);
        let read = read_queue(root).noted("device", "requests-unreadable");
        let mut queue = read.unwrap_or_default();
        let mut moved = false;
        for item in &mut queue {
            moved |= item.goes_by(from, to);
        }
        if moved {
            write_queue(root, &queue).noted("device", "requests-not-moved");
        }
    }

    /// What this makes of the part, when it is the one open here.
    fn of_open<T>(
        &self,
        work_id: &str,
        branch_id: &str,
        made: impl FnOnce(&Open) -> Option<T>,
    ) -> Option<T> {
        self.state()
            .open
            .as_ref()
            .filter(|open| open.work_id() == work_id && open.branch_id() == branch_id)
            .and_then(made)
    }

    /// Says where in a part a request is about so that the Mac finds it, which has only the file: a passage goes with the names a reading
    /// of it gives, and a draft with the words that are where it goes. False when the phone no longer has open the text she chose: the
    /// request is then about no words, never about others.
    fn placed_for_the_mac(&self, call: &mut AiCall) -> bool {
        let passage = |work_id: &str, branch_id: &str, selection: &mut ReviewSelection| {
            selection.ranges = self
                .of_open(work_id, branch_id, |open| {
                    renamed(open, selection, Names::File)
                })
                .unwrap_or_default();
            !selection.ranges.is_empty()
        };
        match call {
            AiCall::Send {
                work_id,
                request:
                    ChatRequest::Send {
                        branch_id: Some(part),
                        selection: Some(selection),
                        ..
                    },
                ..
            } => passage(work_id, part, selection),
            AiCall::Read {
                work_id,
                branch_id,
                request,
                ..
            } => match &mut request.selection {
                Some(selection) => passage(work_id, branch_id, selection),
                None => true,
            },
            AiCall::Draft {
                work_id,
                branch_id,
                action: DraftAction::Request { cursor, .. },
                anchor,
                ..
            } => {
                *anchor = self.of_open(work_id, branch_id, |open| {
                    DraftAnchor::capture(open, cursor.clone()).ok()
                });
                // The caret stays for a Mac from before the words went with it.
                cursor.take_if(|_| anchor.is_none());
                anchor.is_some()
            }
            _ => true,
        }
    }

    /// Keeps a request of hers until the Mac takes it, and gives it its id. It is the author's own words and stays on the phone,
    /// outside what travels with the space. One whose place in the text is gone stays too, and says so.
    ///
    /// # Errors
    /// When the queue is full or cannot be written.
    pub fn ai_enqueue(&self, mut call: AiCall, branch_id: &str) -> Result<Queued, EngineError> {
        let root = self.phone_queue_root()?;
        let id = random::uuid().map_err(|e| EngineError::Io(e.to_string()))?;
        call.with_id(&id);
        let placed = self.placed_for_the_mac(&mut call);
        let (kind, text) = words_of(&call);
        let item = Queued {
            id,
            at: (self.now)(),
            work_id: call.work().to_owned(),
            branch_id: branch_id.to_owned(),
            kind,
            text,
            state: if placed { "waiting" } else { "refused" }.to_owned(),
            reason: (!placed).then(|| "stale".to_owned()),
            call,
        };
        let _one = guard(&self.outbox.queue);
        let mut queue = queue_to_write(&root)?;
        if queue.len() >= QUEUED {
            return Err(EngineError::Invalid(
                "too many requests wait for the Mac".to_owned(),
            ));
        }
        queue.push(item.clone());
        write_queue(&root, &queue)?;
        Ok(item)
    }

    /// Drops a request that waits, or asks the Mac again for one it refused.
    ///
    /// # Errors
    /// When the queue cannot be written.
    pub fn ai_dequeue(&self, id: &str, again: bool) -> Result<(), EngineError> {
        let root = self.phone_queue_root()?;
        let _one = guard(&self.outbox.queue);
        let mut queue = queue_to_write(&root)?;
        if again {
            for item in queue.iter_mut().filter(|item| item.id == id) {
                "waiting".clone_into(&mut item.state);
                item.reason = None;
            }
        } else {
            queue.retain(|item| item.id != id);
        }
        write_queue(&root, &queue)
    }

    fn settle(
        &self,
        root: &Path,
        id: &str,
        outcome: Option<(&str, &str)>,
    ) -> Result<(), EngineError> {
        let _one = guard(&self.outbox.queue);
        let mut queue = queue_to_write(root)?;
        match outcome {
            None => queue.retain(|item| item.id != id),
            Some((state, reason)) => {
                for item in queue.iter_mut().filter(|item| item.id == id) {
                    state.clone_into(&mut item.state);
                    item.reason = Some(reason.to_owned());
                }
            }
        }
        write_queue(root, &queue)
    }

    /// Sends what waits to the Mac, in the order it was asked: first a sync, so that the Mac works on her latest text, then each
    /// request. A request leaves the queue only when the Mac says it took it; the Mac knows a request by its id, so one whose
    /// answer was lost is asked again and never run twice. When the Mac cannot be reached everything stays.
    ///
    /// # Errors
    /// When the Mac cannot be reached or the phone cannot read or write.
    pub async fn ai_flush(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<Flushed, SyncError> {
        let root = self.phone_queue_root().map_err(unwritten)?;
        let _one = self.outbox.flushing.lock().await;
        let waiting: Vec<Queued> = self
            .ai_queue()
            .map_err(unwritten)?
            .into_iter()
            .filter(|item| item.state == "waiting")
            .collect();
        let mut report = Flushed::default();
        if waiting.is_empty() {
            return Ok(report);
        }
        let synced = self.sync_with_mac(identity, target, device, progress).await;
        let waiting = self.or_all_wait(&root, &waiting, synced)?;
        let mut session = self.session(identity, target).await?;
        for (index, item) in waiting.iter().enumerate() {
            match self.send_queued(&root, &mut session, item).await? {
                Taken::Started(one) => report.sent.push(one),
                Taken::Refused => {}
                Taken::Busy => {
                    // The Mac is in use or running something: this and the rest wait for a later time.
                    report.busy = true;
                    report.waiting = u32::try_from(waiting.len() - index).unwrap_or(u32::MAX);
                    break;
                }
            }
        }
        Ok(report)
    }

    /// Lets these requests go on after the sync they need, as the queue holds them by then: the sync may have moved what one is about.
    /// When the Mac is there and did not take it, they wait and say why.
    fn or_all_wait<T>(
        &self,
        root: &Path,
        waiting: &[Queued],
        synced: Result<T, SyncError>,
    ) -> Result<Vec<Queued>, SyncError> {
        if let Err(SyncError::Refused(reason)) = &synced {
            for item in waiting {
                self.settle(root, &item.id, Some(("waiting", reason)))
                    .map_err(unwritten)?;
            }
        }
        synced?;
        let mut queue = self.ai_queue().map_err(unwritten)?;
        queue.retain(|item| waiting.iter().any(|asked| asked.id == item.id));
        Ok(queue)
    }

    /// Asks the Mac for one queued request and settles it in the queue by what the Mac said.
    async fn send_queued(
        &self,
        root: &Path,
        session: &mut Session,
        item: &Queued,
    ) -> Result<Taken, SyncError> {
        let started = match self.send_one(session, item).await? {
            AiReply::Started {
                conversation_id, ..
            } => conversation_id,
            reply @ (AiReply::Draft { .. }
            | AiReply::Polish { .. }
            | AiReply::Attribution { .. }
            | AiReply::Models { .. }
            | AiReply::Spelling { .. }) => self.taken_entry(&reply),
            AiReply::Refused { reason, detail } => {
                return self.not_taken(root, &item.id, &reason, &detail);
            }
            _ => {
                return Err(SyncError::Link(ClientError::Protocol));
            }
        };
        self.settle(root, &item.id, None).map_err(unwritten)?;
        Ok(Taken::Started(FlushedOne {
            id: item.id.clone(),
            conversation_id: started,
            work_id: item.work_id.clone(),
            branch_id: item.branch_id.clone(),
        }))
    }

    /// Settles a request the Mac did not take: it stays in the queue and says why, and one the Mac will not do is not sent again.
    fn not_taken(
        &self,
        root: &Path,
        id: &str,
        reason: &str,
        detail: &str,
    ) -> Result<Taken, SyncError> {
        let busy = format!("busy: {detail}");
        let (state, why, taken) = match reason {
            // The Mac is in use or running something.
            "busy" => ("waiting", busy.as_str(), Taken::Busy),
            // The Mac opened another space since: it waits for this one.
            OTHER_SPACE => ("waiting", reason, Taken::Busy),
            _ => ("refused", reason, Taken::Refused),
        };
        self.settle(root, id, Some((state, why)))
            .map_err(unwritten)?;
        Ok(taken)
    }

    /// Something came from the Mac, or a change of hers moved files, and her screens show what was there before.
    pub(crate) fn arrived(&self) {
        self.outbox.arrivals.fetch_add(1, Ordering::Relaxed);
    }

    /// How many things have come from the Mac since the app opened, by any sync: the ones the app starts, the ones a request for the
    /// Mac starts and the ones that were cut; a change of hers that moves files counts too. When it is not what it was, what the
    /// screens read is old.
    #[must_use]
    pub fn arrivals(&self) -> u64 {
        self.outbox.arrivals.load(Ordering::Relaxed)
    }

    /// Keeps a sync from starting while a choice of hers is put away. One that runs already would write over it what it knew before.
    pub(crate) fn between_syncs(&self) -> Result<tokio::sync::MutexGuard<'_, ()>, EngineError> {
        let syncing = self.outbox.syncing.try_lock();
        syncing.map_err(|_| EngineError::Busy)
    }

    /// Keeps the phone from sending or syncing while this is held; nothing while it does either.
    pub(crate) fn phone_is_quiet(&self) -> Option<[tokio::sync::MutexGuard<'_, ()>; 2]> {
        let sending = self.outbox.flushing.try_lock().ok()?;
        Some([sending, self.outbox.syncing.try_lock().ok()?])
    }

    /// Asks the Mac one thing that is not kept in the queue (following a run, reading conversations, deciding on a proposal),
    /// after a sync when `sync_first` is asked, so that the Mac works on her latest text.
    ///
    /// # Errors
    /// When the Mac cannot be reached or refuses the sync.
    pub async fn ask_mac(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        mut call: AiCall,
        sync_first: bool,
    ) -> Result<AiReply, SyncError> {
        if !self.placed_for_the_mac(&mut call) {
            return Ok(AiReply::refused("stale"));
        }
        // A phone that does not know which space it holds learns it by a sync.
        if sync_first || self.linked_space().is_none() {
            self.sync_with_mac(identity, target, device, &|_| {})
                .await?;
        }
        let mut session = self.session(identity, target).await?;
        let asked = call.clone();
        let reply = session.ai(call).await?;
        self.keep_from_mac(&reply);
        self.note_hers(&asked, &reply);
        Ok(reply)
    }
}
