use std::path::Path;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::{Heeded, Level, Line, note};
use crate::engine::{Engine, State};
use crate::library::payload::SpaceStatus;
use crate::library::space::{self, Launch};
use crate::store;

/// The landmark of a space opened or refused: every file and folder named from here on is inside it.
pub(crate) fn note_launch(launch: &Launch) {
    let (level, line) = match launch {
        Launch::None => return,
        Launch::Space(_) => (Level::Info, Line::new("space", "opened")),
        Launch::NotASpace { .. } => (Level::Warn, Line::new("space", "refused").code("notASpace")),
    };
    note(level, line);
}

impl Engine {
    /// What the phone remembers of the Mac it last met: that Mac's commit and the hash of each file it came with, by path inside
    /// the space. The phone's own changes are the files whose hash differs.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn phone_base(
        &self,
    ) -> Result<(String, std::collections::BTreeMap<String, String>), EngineError> {
        let base = store::phone_base(&self.root()?);
        Ok((base.commit, base.files))
    }

    /// Points the engine at the folder the app was launched on. Nothing is written to it: only what was half done there when the
    /// app stopped is finished or undone.
    pub fn open_space(&self, folder: &Path) {
        if self.phone {
            // One that made way for this and could not be deleted then.
            store::clear_aside(folder).noted("space", "old-copy-not-deleted");
        }
        // The file that marks it as a space may be what a save left aside.
        store::restore_space_files(folder);
        self.launch(space::launch(folder));
    }

    /// Leaves the engine with no space open: whatever was on its way finds none to write in.
    pub(crate) fn close_space(&self) {
        self.launch(Launch::None);
    }

    /// Changes what the app is on. What waits in the space she leaves is done there first, and nothing the engine held of it is left.
    pub(crate) fn launch(&self, launch: Launch) {
        note_launch(&launch);
        let _answered = self.space_gate.close();
        self.close_work();
        let _server = self.leave_work();
        let _one_at_a_time = lock(&self.recording);
        let mut state = self.state();
        *lock(&self.mention_work) = None;
        if self.phone
            && let Ok(root) = launch.space()
        {
            store::use_phone_side(root);
            // One it could not be given now is tried again the next time the space is opened.
            store::creation::start_phone_versions(root).noted("versions", "not-started");
        }
        // Nothing of the space she leaves goes into the next one: not even what «Deshacer» could still put back.
        *state = State::at_start();
        state.enter(launch);
    }

    /// What the app was launched on, with the works of the space.
    ///
    /// The library asks this every moment, so the works are listed with the state let go: listing reads every tree, and may ask
    /// git.
    #[must_use]
    pub fn space_status(&self) -> SpaceStatus {
        let (root, known) = {
            let state = self.state();
            match &state.launch {
                Launch::Space(root) => (root.clone(), state.library.known_ids()),
                _ => return unlisted(&state.launch),
            }
        };
        let works = space::works(&root, &self.kit);
        let mut state = self.state();
        // A tree of the library that was not found and is there now was caught while a save had its file aside.
        let missed = |id: &String| {
            !works.iter().any(|work| work.id == *id) && space::is_tree(&root.join(id))
        };
        let stands = state.launch.space().is_ok_and(|now| now == root)
            && state.library.known_ids() == known
            && !known.iter().any(missed);
        if stands {
            return self.status_of(&mut state, &root, works);
        }
        // Something changed meanwhile: it is listed again, with nothing changing under it.
        match state.launch.clone() {
            Launch::Space(root) => self.library_status(&mut state, &root),
            other => unlisted(&other),
        }
    }
}

/// What is said of a launch that has no works to list.
fn unlisted(launch: &Launch) -> SpaceStatus {
    match launch {
        Launch::NotASpace { name, .. } => SpaceStatus::NotASpace {
            folder: name.clone(),
        },
        _ => SpaceStatus::None,
    }
}
