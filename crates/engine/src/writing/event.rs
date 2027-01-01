//! What the writing tells the windows: what changed under the open text, and that the versions grew.

use crate::writing::outside_files::OutsideNotice;
use crate::writing::payload::OutsideChange;

#[derive(Debug, Clone)]
pub enum WritingEvent {
    /// The open branch's file changed on disk in a way Vivarium did not write.
    PartChangedOutside(OutsideChange),
    /// Other programs changed texts of the open work, and they have stopped.
    FilesChangedOutside(OutsideNotice),
    /// A text she was told had changed says again what it said before: whoever still tells of it has nothing left to offer.
    TakenBack { work_id: String, id: String },
    /// A version was recorded in the author space: the versions of the open branch may have grown.
    VersionsChanged,
}
