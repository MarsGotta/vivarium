//! «Eliminar…» on the phone. The phone has no Trash like the Mac's, and a folder erased on it would be erased on the Mac by the
//! next sync, so it never removes a tree itself: it syncs, asks the Mac, the Mac moves the whole folder to its Trash with the
//! engine function the desktop uses, and the tree leaves the phone with the sync that follows.

use std::io;
use std::path::{Path, PathBuf};

use super::{Engine, SyncError, lock};
use crate::error::EngineError;
use crate::hub::{ClientError, Identity, MacTarget};
use crate::space;
use crate::sync::{Call, LeftOut, Reply};

/// Sends a folder to the Trash and says where it is now.
pub(super) type Trash = Box<dyn Fn(&Path) -> io::Result<PathBuf> + Send + Sync>;

/// Whether a file a sync left behind for `reason` is still to reach the Mac: the tree it is in must not go before it does.
fn still_to_pass(reason: &str) -> bool {
    [
        LeftOut::TYPING,
        LeftOut::OPEN,
        LeftOut::AGAIN,
        LeftOut::FAILED,
    ]
    .contains(&reason)
}

/// Whether `folder` is one plain visible name.
fn is_a_name(folder: &str) -> bool {
    !folder.is_empty() && !folder.starts_with('.') && !folder.contains(['/', '\\', '\0'])
}

impl Engine {
    /// Hands over the Mac's Trash. Without it, a phone's request to eliminate a tree is refused.
    pub fn set_trash(&self, trash: Trash) {
        drop(self.trash.set(trash));
    }

    /// The Mac's answer to a phone that asks to eliminate the tree in `folder`.
    pub(super) fn trash_for_phone(&self, folder: &str) -> Reply {
        match self.sent_to_the_trash(folder) {
            Ok(()) => Reply::Trashed,
            Err(reason) => Reply::refused(reason),
        }
    }

    fn sent_to_the_trash(&self, folder: &str) -> Result<(), &'static str> {
        if !is_a_name(folder) {
            return Err("path");
        }
        let tree = lock(&self.state).work(folder).map_err(|_| "notFound")?;
        if space::summary(&tree, &self.kit).is_none() {
            return Err("notFound");
        }
        // What she has open on the Mac may hold words that are not saved yet.
        if self.open_on_this_mac(folder) {
            return Err("open");
        }
        let take = self.trash.get().ok_or("held")?;
        // The Mac's own «Deshacer» stays about the tree she sent from the Mac.
        let mine = lock(&self.state).library.trashed.take();
        let went = self.trash_tree(folder, take);
        lock(&self.state).library.trashed = mine;
        match went {
            Ok(_) => Ok(()),
            Err(EngineError::Busy) => Err("busy"),
            Err(_) => Err("held"),
        }
    }

    /// Whether a window of the desktop shows the tree; one a phone's request opened is shown by none.
    fn open_on_this_mac(&self, folder: &str) -> bool {
        let served = {
            let server = lock(&self.server);
            if server.for_phone {
                return false;
            }
            server.has(folder)
        };
        served
            || lock(&self.state)
                .open
                .as_ref()
                .is_some_and(|open| open.work_id == folder)
    }

    /// Asks the Mac to send the tree in `folder` to its Trash, once all of it is there, and syncs so that it leaves this phone.
    ///
    /// # Errors
    /// When the Mac cannot be reached, the tree has not wholly passed to it (`conflict`, `open`), or the Mac refuses: `open` and
    /// `held` when something holds it, `busy` while the AI works on it, `notFound`.
    pub async fn ask_mac_to_trash(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        folder: &str,
    ) -> Result<(), SyncError> {
        self.sync_with_mac(identity, target, device, &|_| {})
            .await?;
        self.all_of_it_passed(folder)?;
        let mut session = self.session(identity, target).await?;
        let call = Call::Trash {
            folder: folder.to_owned(),
        };
        match session.call(call).await? {
            Reply::Trashed => {}
            Reply::Refused { reason } => return Err(SyncError::Refused(reason)),
            _ => return Err(SyncError::Link(ClientError::Protocol)),
        }
        // It is in the Mac's Trash. A sync cut here leaves it on this phone until the next one, which takes it.
        if self
            .sync_with_mac(identity, target, device, &|_| {})
            .await
            .is_ok()
        {
            self.forget_missing_work(folder);
        }
        Ok(())
    }

    fn all_of_it_passed(&self, folder: &str) -> Result<(), SyncError> {
        let state = self
            .sync_state()
            .map_err(|error| SyncError::Failed(error.to_string()))?;
        let inside = |path: &str| {
            path.strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/'))
        };
        if state.conflicts.iter().any(|held| inside(&held.path)) {
            return Err(SyncError::Refused("conflict".to_owned()));
        }
        let waits = state
            .left
            .iter()
            .any(|left| inside(&left.path) && still_to_pass(&left.reason));
        if waits {
            return Err(SyncError::Refused("open".to_owned()));
        }
        Ok(())
    }
}
