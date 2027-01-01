//! Which of what Vivarium keeps under `.vivarium/` leaves a device. The copy in the cloud takes all of it but what is one
//! device's own. The sync with a paired phone or tablet takes only the files it is told, since the rest of what the two share
//! travels as messages of its own. A new hidden file that is not for both says so here.

use crate::kit::WORK_TYPES;
use crate::store::layout::{MAP_PINS, PUBLICATION};
use crate::story::metrics_aside;
use crate::voice::memory;

/// Where the sync looks for a hidden file.
#[derive(Clone, Copy)]
enum Synced {
    /// It does not travel by the sync.
    No,
    /// The space's own.
    Space,
    /// Each work's.
    Works,
    /// The space's own and each work's.
    Both,
}

struct Hidden {
    /// Its path in the space or in a work: a file, or a folder with all that is in it.
    path: &'static str,
    /// Whether it goes to the copy in the cloud.
    copied: bool,
    synced: Synced,
}

/// What is one device's own.
const fn stays(path: &'static str) -> Hidden {
    Hidden {
        path,
        copied: false,
        synced: Synced::No,
    }
}

/// What goes to the copy and, where `synced` says, by the sync too.
const fn goes(path: &'static str, synced: Synced) -> Hidden {
    Hidden {
        path,
        copied: true,
        synced,
    }
}

const HIDDEN: [Hidden; 12] = [
    // What was taken out waits here for «Deshacer», on the device it was taken out on.
    stays(".vivarium/removed"),
    // The index and what can be made again, and what is half done.
    stays(".vivarium/cache"),
    stays(".vivarium/tmp"),
    stays(".vivarium/phone"),
    stays(".vivarium/migration"),
    stays(".vivarium/comment-decisions"),
    stays(".vivarium/space"),
    goes(WORK_TYPES, Synced::Both),
    goes(MAP_PINS, Synced::Both),
    goes(metrics_aside::AT, Synced::Both),
    // What the voice keeps beside its files (the versions of each trait, what she said is not her): Tu voz writes it on both sides.
    goes(memory::FILE, Synced::Space),
    // What the work said when she last marked it as published: any device says what changed since.
    goes(PUBLICATION, Synced::Works),
];

/// Whether `name`, the one right below `.vivarium/` as `normalize_name` spells it, stays on its device.
pub(super) fn stays_on_its_device(name: &str) -> bool {
    HIDDEN
        .iter()
        .any(|hidden| !hidden.copied && hidden.path.strip_prefix(".vivarium/") == Some(name))
}

/// The hidden files of the space itself that the sync takes.
pub(crate) fn synced_of_the_space() -> impl Iterator<Item = &'static str> {
    HIDDEN
        .iter()
        .filter(|hidden| matches!(hidden.synced, Synced::Space | Synced::Both))
        .map(|hidden| hidden.path)
}

/// The hidden files of one work that the sync takes, by their path inside the work.
pub(crate) fn synced_of_a_work() -> impl Iterator<Item = &'static str> {
    HIDDEN
        .iter()
        .filter(|hidden| matches!(hidden.synced, Synced::Works | Synced::Both))
        .map(|hidden| hidden.path)
}
