//! The library's actions on the phone, each the engine function the desktop's own command calls: what a tree is at, putting it
//! away, its name, the order of the list, the folders that are not in it, and «Eliminar…», which the Mac carries out.

use vivarium_engine::{LibraryOrder, MacTarget, SyncError, TreeState};

use super::ai::MacLink;
use super::link::{LinkError, identity, run, runtime};
use super::{MobileError, Space, json};

/// A value of the desktop's payloads from the word the screens send.
fn word<T: serde::de::DeserializeOwned>(said: String) -> Result<T, MobileError> {
    serde_json::from_value(serde_json::Value::String(said)).map_err(|error| MobileError::Failed {
        detail: error.to_string(),
    })
}

#[uniffi::export]
impl Space {
    /// Writes what the author says a tree is at (`TreeState`), or takes it back to saying nothing.
    pub fn set_tree_state(
        &self,
        work_id: String,
        state: Option<String>,
    ) -> Result<(), MobileError> {
        let state = state.map(word::<TreeState>).transpose()?;
        self.engine.set_tree_state(&work_id, state)?;
        Ok(())
    }

    /// Puts a tree away, or takes it back to the library. `on` is the day it had been archived, when this takes a recovery back.
    pub fn archive_tree(
        &self,
        work_id: String,
        archived: bool,
        on: Option<String>,
    ) -> Result<(), MobileError> {
        self.engine
            .archive_tree(&work_id, archived, on.as_deref())?;
        Ok(())
    }

    /// Gives a tree another name; its folder keeps the one it has.
    pub fn rename_tree(&self, work_id: String, name: String) -> Result<(), MobileError> {
        self.engine.rename_tree(&work_id, &name)?;
        Ok(())
    }

    /// How the library is ordered (`LibraryOrder`), after changing it to `next` when one is given.
    pub fn library_order(&self, next: Option<String>) -> Result<String, MobileError> {
        let next = next.map(word::<LibraryOrder>).transpose()?;
        json(&self.engine.library_order(next)?)
    }

    /// The folders of this phone's space that are not in the library (`FolderOffer[]`). Nothing is written.
    pub async fn folder_offers(&self) -> Result<String, MobileError> {
        let engine = self.engine.clone();
        let failed = |error: &dyn std::fmt::Display| MobileError::Failed {
            detail: error.to_string(),
        };
        let task = runtime()
            .map_err(|error| failed(&error))?
            .spawn_blocking(move || engine.folder_offers());
        json(&task.await.map_err(|error| failed(&error))??)
    }

    /// Asks the Mac to send a tree to its Trash. Says `done`, or why it stays: `away`, when the Mac cannot be reached, or the
    /// Mac's word (`open`, `held`, `busy`, `conflict`, `notFound`, `otherSpace`…).
    pub async fn trash_tree_on_mac(
        &self,
        link: MacLink,
        work_id: String,
    ) -> Result<String, LinkError> {
        let me = identity(link.key_der, link.certificate_der)?;
        let target = MacTarget {
            fingerprint: link.fingerprint,
            port: link.port,
            addresses: link.addresses,
        };
        let device = link.device_name;
        let engine = self.engine.clone();
        run(async move {
            match engine
                .ask_mac_to_trash(&me, &target, &device, &work_id)
                .await
            {
                Ok(()) => Ok("done".to_owned()),
                Err(SyncError::Refused(reason)) => Ok(reason),
                Err(error) => Err(LinkError::from(error)),
            }
        })
        .await
    }
}
