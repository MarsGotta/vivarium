//! The Mac's half of «Eliminar…» on a phone: the whole folder of the tree goes to the Mac's Trash, with the engine
//! function the desktop uses.

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::library::space;
use crate::phone::rounds::Reply;

/// Whether `folder` is one plain visible name.
fn is_a_name(folder: &str) -> bool {
    !folder.is_empty() && !folder.starts_with('.') && !folder.contains(['/', '\\', '\0'])
}

impl Engine {
    /// The Mac's answer to a phone that asks to eliminate the tree in `folder`.
    pub(crate) fn trash_for_phone(&self, folder: &str) -> Reply {
        match self.sent_to_the_trash(folder) {
            Ok(()) => Reply::Trashed,
            Err(reason) => Reply::refused(reason),
        }
    }

    fn sent_to_the_trash(&self, folder: &str) -> Result<(), &'static str> {
        if !is_a_name(folder) {
            return Err("path");
        }
        let tree = self.state().work(folder).map_err(|_| "notFound")?;
        if !space::is_tree(&tree) {
            return Err("notFound");
        }
        // What she has open on the Mac may hold words that are not saved yet.
        if self.open_on_this_mac(folder) {
            return Err("open");
        }
        // The Mac's own «Deshacer» stays about the tree she sent from the Mac.
        let mine = self.state().library.trashed.take();
        let went = self.trash_tree(folder);
        self.state().library.trashed = mine;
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
            || self
                .state()
                .open
                .as_ref()
                .is_some_and(|open| open.work_id() == folder)
    }
}
