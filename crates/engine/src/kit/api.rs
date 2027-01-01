//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

use std::path::Path;

use vivarium_core::Kit;

use crate::engine::Engine;
use crate::kit::files::KitFiles;
use crate::kit::{self, VoiceKind};

impl Engine {
    /// The kit a work is of: the one its `index.md` names, or the default for a work that names none.
    pub(crate) fn kit_for(&self, work: &Path) -> &Kit {
        kit::of_work(work).map_or(&self.kit, |data| &data.kit)
    }

    /// The kit as the work uses it: its form's preset and the types the work added.
    pub(crate) fn work_kit(&self, work: &Path) -> std::borrow::Cow<'_, Kit> {
        self.kit_in(&KitFiles::new(work))
    }

    /// [`Self::work_kit`] for who reads other things of the same files.
    pub(crate) fn kit_in(&self, files: &KitFiles) -> std::borrow::Cow<'_, Kit> {
        files.shape(files.data().map_or(&self.kit, |data| &data.kit))
    }

    /// The kind of writing the work's voice is kept for in the author space.
    pub(crate) fn voice_kind_for(&self, work: &Path) -> &VoiceKind {
        kit::of_work(work).map_or(&self.voice_kind, |data| &data.voice)
    }
}
