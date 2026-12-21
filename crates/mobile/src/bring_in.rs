//! Bringing a folder in from Files. The phone copies the folder the author picked into its own space (the engine's
//! `copy_in_folder`, one file at a time through its store, never following a link) and reads its inventory without writing
//! anything; every other step is the Mac's, asked through the hub as the engine's own `BringInCall` and answered as its
//! `BringInReply`, whose payloads are the desktop's (`Migration`, `MigrationOffer`, `ConflictTexts`), typed in
//! `ui/src/engine/bindings.ts`. The phone never converts a file: the Mac's result reaches it by a sync.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use vivarium_engine::{BringInCall, BringInReply, MacTarget};

use super::ai::MacLink;
use super::link::{LinkError, identity, run, runtime};
use super::{MobileError, Space, json};

/// How far the copy that runs now has got. A phone copies one folder at a time.
static COPYING: Mutex<Option<(u32, u32)>> = Mutex::new(None);

fn set_copying(progress: Option<(u32, u32)>) {
    *COPYING.lock().unwrap_or_else(PoisonError::into_inner) = progress;
}

/// How far the copy that runs has got, as JSON (`{"done":3,"total":40}`); nothing when none runs.
#[uniffi::export]
#[must_use]
pub fn bring_in_progress() -> Option<String> {
    let progress = *COPYING.lock().unwrap_or_else(PoisonError::into_inner);
    progress.map(|(done, total)| format!("{{\"done\":{done},\"total\":{total}}}"))
}

fn failed(error: impl std::fmt::Display) -> MobileError {
    MobileError::Failed {
        detail: error.to_string(),
    }
}

fn link_failed(error: impl std::fmt::Display) -> LinkError {
    LinkError::Failed {
        detail: error.to_string(),
    }
}

#[uniffi::export]
impl Space {
    /// Copies the folder the author picked in Files (its path, as the system's picker gave it, with access to it) into this
    /// space as a folder to bring in, and says under which name and what stayed behind (`CopiedFolder`). `shown_as` is how the
    /// screen names where it came from. The picked folder is only read.
    ///
    /// # Errors
    /// When the folder cannot be read, is not one the desktop brings in, or its copy cannot be made.
    pub async fn bring_in_copy(
        &self,
        source: String,
        shown_as: String,
    ) -> Result<String, MobileError> {
        let engine = self.engine.clone();
        let task = runtime().map_err(failed)?.spawn_blocking(move || {
            engine.copy_in_folder(Path::new(&source), &shown_as, &|done, total| {
                set_copying(Some((done, total)));
            })
        });
        let copied = task.await;
        set_copying(None);
        json(&copied.map_err(failed)??)
    }

    /// The folders of this phone's space that wait to be brought in, read on the phone (`MigrationOffer[]`).
    pub fn bring_in_offers(&self) -> Result<String, MobileError> {
        json(&self.engine.migration_offers())
    }

    /// What the phone itself reads of a folder to bring in, writing nothing (`Migration`): its inventory. The rest is the Mac's.
    pub fn bring_in_view(&self, folder: String) -> Result<String, MobileError> {
        json(&self.engine.migration(&folder)?)
    }

    /// Where each folder the phone copied in came from, by its name in the space, as the screen names it.
    pub fn brought_from(&self) -> Result<String, MobileError> {
        json(&self.engine.brought_from()?)
    }

    /// Asks the Mac one step of bringing a folder in (`BringInCall` as JSON). With `sync_first` the phone syncs before, so that the
    /// Mac has the folder and her latest text (`BringInReply`).
    ///
    /// # Errors
    /// When the Mac cannot be reached or the phone cannot sync.
    pub async fn bring_in_ask(
        &self,
        link: MacLink,
        call_json: String,
        sync_first: bool,
    ) -> Result<String, LinkError> {
        let me = identity(link.key_der, link.certificate_der)?;
        let target = MacTarget {
            fingerprint: link.fingerprint,
            port: link.port,
            addresses: link.addresses,
        };
        let device = link.device_name;
        let call: BringInCall = serde_json::from_str(&call_json).map_err(link_failed)?;
        let engine = self.engine.clone();
        let reply: BringInReply = run(async move {
            engine
                .ask_mac_bring_in(&me, &target, &device, call, sync_first)
                .await
                .map_err(LinkError::from)
        })
        .await?;
        serde_json::to_string(&reply).map_err(link_failed)
    }
}
