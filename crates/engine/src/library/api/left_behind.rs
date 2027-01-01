//! What was half done in the space when the app stopped, as when it is killed or the computer goes off: a version, a save, a move of
//! files. It is finished or undone before anything there is read, so that no file is missing from its place.

use std::path::Path;

use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, State};
use crate::library::space::Launch;
use crate::store::{self, Directory, review};

impl State {
    /// Has this as what the app is on, with what was half done in the space finished or undone.
    pub(crate) fn enter(&mut self, launch: Launch) {
        self.launch = launch;
        if let Ok(root) = self.launch.space()
            && let Ok(space) = Directory::open(root)
        {
            store::recover_history(root);
            self.settle_files(&space);
        }
    }

    /// The files of the space itself and those of each of its folders: one whose `index.md` was moved aside is no work until then.
    fn settle_files(&mut self, space: &Directory) {
        store::restore_space_files(space.path());
        for (name, is_dir) in space.entries(Path::new("")).unwrap_or_default() {
            if !is_dir || name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let Ok(folder) = Directory::open(&space.path().join(name)) else {
                continue;
            };
            let _files = review::lock_at(&folder);
            store::recover_branch_move(&folder).noted("work", "branch-move-recovery");
            store::restore_interrupted_saves(folder.path());
            self.store
                .recover_root_move(&folder)
                .noted("work", "root-move-recovery");
        }
    }
}

impl Engine {
    /// The same in a space that is open, before the copy or a device is told what is in it.
    pub(crate) fn settle_files(&self, space: &Directory) {
        self.state().settle_files(space);
    }
}
