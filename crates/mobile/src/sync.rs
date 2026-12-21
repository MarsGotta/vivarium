//! Keeping this phone's author space and its Mac's the same: the sync itself, how far it has got, what waits for the author and what
//! she chooses. The channel and every rule are the engine's; this file turns its types into the bridge's.

use std::sync::{Mutex, PoisonError};

use vivarium_engine::{MacTarget, SyncChoice, SyncProgress};

use super::link::{LinkError, identity, run};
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

#[uniffi::export]
impl Space {
    /// What differs from the Mac's last state and what waits for the author's choice, as JSON (`SyncState`).
    pub fn sync_state(&self) -> Result<String, MobileError> {
        json(&self.engine.sync_state()?)
    }

    /// Settles a text both sides changed: `mine` keeps the phone's, `mac` puts the Mac's in its place by a save like any other.
    pub fn resolve_sync_conflict(&self, path: String, choice: String) -> Result<(), MobileError> {
        Ok(self
            .engine
            .resolve_sync_conflict(&path, choice_of(&choice)?)?)
    }

    /// Settles a note of the part at `path` both sides changed: `mine` keeps hers, `mac` puts the Mac's in its place (or takes hers out
    /// when the Mac deleted it). Her choice travels at the next sync.
    pub fn resolve_note_conflict(
        &self,
        path: String,
        id: String,
        choice: String,
    ) -> Result<(), MobileError> {
        Ok(self
            .engine
            .resolve_note_conflict(&path, &id, choice_of(&choice)?)?)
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
