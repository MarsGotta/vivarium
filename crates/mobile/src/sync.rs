//! Keeping this phone's author space and its Mac's the same: the sync itself, how far it has got, what waits for the author and what
//! she chooses. The channel and every rule are the engine's; this file turns its types into the bridge's.

use std::sync::{Mutex, PoisonError};

use vivarium_engine::{EngineError, MacTarget, StartedOver, SyncChoice, SyncProgress};

use super::link::{LinkError, identity, run};
use super::review::{Reviewed, reviewed};
use super::{MobileError, Space, json};

/// How far the sync that runs now has got, for a quiet line on a screen. A phone runs one sync at a time.
static PROGRESS: Mutex<Option<SyncProgress>> = Mutex::new(None);

pub(crate) fn set_progress(progress: Option<SyncProgress>) {
    *PROGRESS.lock().unwrap_or_else(PoisonError::into_inner) = progress;
}

/// How far the running sync has got, as JSON (`{"stage":"receiving","done":3,"total":40}`); nothing when none runs.
#[uniffi::export]
pub fn sync_progress() -> Option<String> {
    let progress = *PROGRESS.lock().unwrap_or_else(PoisonError::into_inner);
    progress.and_then(|progress| serde_json::to_string(&progress).ok())
}

/// Her choice on the sheet, in the bridge's words.
fn choice_of(choice: &str) -> Result<SyncChoice, MobileError> {
    match choice {
        "mine" => Ok(SyncChoice::Mine),
        "mac" => Ok(SyncChoice::Mac),
        other => Err(MobileError::Failed {
            detail: format!("not a choice: {other}"),
        }),
    }
}

/// How a choice of hers ended: `done`; `busy` while a sync runs, to be asked again until it ends; or `changed` when what she was shown
/// is not what there is now. Only `done` settles anything.
fn ended(settled: Result<(), EngineError>) -> Result<String, MobileError> {
    let how = match settled {
        Ok(()) => "done",
        Err(EngineError::Busy) => "busy",
        Err(EngineError::ExternalEditConflict) => "changed",
        Err(other) => return Err(other.into()),
    };
    Ok(how.to_owned())
}

#[uniffi::export]
impl Space {
    /// What differs from the Mac's last state and what waits for the author's choice, as JSON (`SyncState`).
    pub fn sync_state(&self) -> Result<String, MobileError> {
        json(&self.engine.sync_state()?)
    }

    /// Settles the passages of a text both sides changed: `mine` keeps the phone's, `mac` puts the Mac's in their place by a save like
    /// any other. `stamp` is the one of what the sheet showed. Says `done`; `busy` while a sync runs, and then it is asked again until
    /// it ends; or `changed` when either text is not the one she was shown. Only `done` settles anything.
    pub fn resolve_sync_conflict(
        &self,
        path: String,
        choice: String,
        stamp: String,
    ) -> Result<String, MobileError> {
        let choice = choice_of(&choice)?;
        ended(self.engine.resolve_sync_conflict(&path, choice, &stamp))
    }

    /// Settles a note of the part at `path` both sides changed: `mine` keeps hers, `mac` puts the Mac's in its place (or takes hers out
    /// when the Mac deleted it). Her choice travels at the next sync. `stamp` is the one of what the sheet showed and what it says is
    /// the same, as for a text.
    pub fn resolve_note_conflict(
        &self,
        path: String,
        id: String,
        choice: String,
        stamp: String,
    ) -> Result<String, MobileError> {
        let choice = choice_of(&choice)?;
        ended(
            self.engine
                .resolve_note_conflict(&path, &id, choice, &stamp),
        )
    }

    /// What is on this device and not on the Mac, as JSON (`Leaving`): what `start_over` would lose.
    pub fn leaving(&self) -> Result<String, MobileError> {
        json(&self.engine.leaving()?)
    }

    /// Takes the author space off this device and leaves an empty one in its place, to take another from the Mac. `stamp` is the one
    /// of what she was told would be lost. Says `done`, and then this handle is spent and the folder has to be opened again; `busy`
    /// while the phone talks to its Mac; or `changed` when what would be lost is not that any more. Only `done` touches anything.
    ///
    /// # Errors
    /// When the folder cannot be changed: the space is as it was.
    pub fn start_over(&self, stamp: String) -> Result<String, MobileError> {
        let ended = match self.engine.start_over(&stamp)? {
            StartedOver::Done => "done",
            StartedOver::Busy => "busy",
            StartedOver::Changed => "changed",
        };
        Ok(ended.to_owned())
    }

    /// How many things have come from the Mac since the app opened, whichever call synced, or were moved by a change of hers: when
    /// it changes, what the screens read is old.
    pub fn arrivals(&self) -> u64 {
        self.engine.arrivals()
    }

    /// What the syncs brought that she did not do here (`OutsideNotice[]` as JSON, one for each work): each is taken once.
    pub fn take_arrived(&self) -> Result<String, MobileError> {
        json(&self.engine.take_arrived())
    }

    /// Where the syncs, the copy and her changes of levels took each thing since it was last asked (`[from, to][]`, paths in
    /// the space).
    pub fn take_moved(&self) -> Result<String, MobileError> {
        json(&self.engine.take_moved())
    }

    /// The words a sync changed in a text she was told of (`OutsidePassage[]` as JSON).
    pub fn arrived_passages(&self, work_id: String, id: String) -> Result<String, MobileError> {
        json(&self.engine.arrived_passages(&work_id, &id)?)
    }

    /// «Volver a la de antes»: puts back what a text said before the sync changed it.
    pub fn take_back_arrived(&self, work_id: String, id: String) -> Reviewed {
        reviewed(self.engine.take_back_arrived(&work_id, &id))
    }

    /// «Recuperarla»: puts the file of a part that is not in the work any more back as it last was: as the versions keep it, or as a
    /// sync found it when it took it away. A file that is there is left as it is.
    pub fn recover_part(&self, work_id: String, part_id: String) -> Reviewed {
        if self.engine.peek_branch(&work_id, &part_id).is_ok() {
            return reviewed(Ok(()));
        }
        let kept = self.engine.restore_deleted(&work_id, &part_id).map(drop);
        reviewed(kept.or_else(|_| self.engine.take_back_arrived(&work_id, &part_id)))
    }

    /// Where the part the editor holds open is now, as JSON (`{"work":"…","part":"…"}`): a sync may have taken it to another place.
    pub fn open_place(&self) -> Option<String> {
        let (work, part) = self.engine.open_place()?;
        serde_json::to_string(&serde_json::json!({ "work": work, "part": part })).ok()
    }

    /// Syncs with the paired Mac and says what it did, as JSON (`SyncReport`). The first one on a phone with no works is the first
    /// copy of the Mac's author space. The connection may drop at any point: what was done stays done and the next sync goes on.
    ///
    /// # Errors
    /// When the Mac cannot be reached, refuses, or the phone cannot read or write.
    pub async fn sync_with_mac(
        &self,
        key_der: Vec<u8>,
        certificate_der: Vec<u8>,
        fingerprint: String,
        port: u16,
        addresses: Vec<String>,
        device_name: String,
    ) -> Result<String, LinkError> {
        let identity = identity(key_der, certificate_der)?;
        let target = MacTarget {
            fingerprint,
            port,
            addresses,
        };
        let engine = self.engine.clone();
        let result = run(async move {
            engine
                .sync_with_mac(&identity, &target, &device_name, &|progress| {
                    set_progress(Some(progress));
                })
                .await
                .map_err(LinkError::from)
        })
        .await;
        set_progress(None);
        let report = result?;
        serde_json::to_string(&report).map_err(|error| LinkError::Failed {
            detail: error.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_made_during_a_sync_is_told_apart_from_one_over_something_old() {
        let how = |refused| ended(Err(refused)).ok();
        assert_eq!(how(EngineError::Busy).as_deref(), Some("busy"));
        assert_eq!(
            how(EngineError::ExternalEditConflict).as_deref(),
            Some("changed")
        );
        assert_eq!(how(EngineError::NotASpace), None);
    }
}
