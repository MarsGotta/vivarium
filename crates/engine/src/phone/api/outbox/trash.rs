//! «Eliminar…» on the phone. The phone has no Trash like the Mac's, and a folder erased on it would be erased on the Mac
//! by the next sync, so it never removes a tree itself: it syncs, asks the Mac, and the tree leaves the phone with the sync that
//! follows.

use crate::engine::Engine;
use crate::phone::link::{ClientError, Identity, MacTarget};
use crate::phone::rounds::told::SyncError;
use crate::phone::rounds::{Call, LeftOut, Reply};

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

impl Engine {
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
            Reply::Refused { reason } => {
                return Err(SyncError::Refused(reason));
            }
            _ => {
                return Err(SyncError::Link(ClientError::Protocol));
            }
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
