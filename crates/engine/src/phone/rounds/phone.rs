//! The phone's side of a sync once the Mac answered. It first remembers what both hold because of the answer, then takes its files
//! to their new places, writes what the Mac has and removes what it has not, noting each thing before and after, so that a sync cut
//! anywhere leaves the phone knowing what it holds. A file that is not what both last held was changed by her meanwhile, and stays.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::base::trouble_log::Heeded;
use crate::phone::rounds::{FileState, LeftOut, Listing, Merged, covers, list};
use crate::store::places::{Agreed, Places};
use crate::store::spelling::left_its_place;
use crate::store::{self, Directory, PhoneBase, Planned};

/// What the last sync left out or left waiting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Left {
    /// What the Mac left out of it.
    pub(crate) on_the_mac: Vec<LeftOut>,
    /// What the phone did not write.
    pub(crate) here: Vec<LeftOut>,
    /// The hash of each file that stays beside another it could be.
    pub(crate) twice: BTreeMap<String, Option<String>>,
}

pub(crate) fn left(root: &Path) -> Left {
    // The next sync says it all again, so one that cannot be read is noted and taken as none.
    let read = store::phone_record(root, store::LEFT_OUT).noted("sync", "left-out-unreadable");
    read.unwrap_or_default()
}

impl Left {
    /// Remembers what each of the files that stay beside another they could be says now.
    pub(crate) fn see_twice(&mut self, space: &Directory, merged: &Merged, places: Places<'_>) {
        let twice = merged
            .left
            .iter()
            .filter(|out| out.reason == LeftOut::TWICE);
        let twice = twice.map(|out| places.on_phone(&out.path));
        self.twice.extend(twice.map(|path| {
            let holds = store::holds(space, &path);
            (path, holds)
        }));
    }
}

/// What the phone holds and what both last held, with what still waits to be moved.
pub(crate) fn holds(space: &Directory, root: &Path) -> std::io::Result<(PhoneBase, Listing)> {
    let mut base = store::phone_base(root);
    let places = Places(&base.places);
    let there: Vec<String> = base
        .files
        .keys()
        .map(|path| places.of_known(path))
        .collect();
    let mut listing = list(space, base.files.keys().chain(&there))?;
    base.places = places.that_stand(|path| {
        let mut files = listing.files.keys();
        listing.unknown(path) || files.any(|file| covers([path], file))
    });
    // A new file at the old name of one that waits to be moved goes once that one has left it on the Mac too.
    let places = Places(&base.places);
    let taken = |path: &&String| places.of_phone(path) == **path && places.of_known(path) != **path;
    for path in listing
        .files
        .keys()
        .filter(taken)
        .cloned()
        .collect::<Vec<_>>()
    {
        listing.files.remove(&path);
        listing.left.push(LeftOut::new(&path, LeftOut::SAME_NAME));
    }
    Ok((base, listing))
}

/// The files of the phone that differ from what both last held, new, changed or gone, as the Mac is told them. What the phone could
/// not read, or does not send, is not among them.
pub(crate) fn changed_files(
    space: &Directory,
    base: &PhoneBase,
    listing: &Listing,
) -> Vec<FileState> {
    let places = Places(&base.places);
    let mut changed: Vec<FileState> = listing
        .files
        .iter()
        .map(|(path, found)| (places.of_phone(path), found))
        .filter(|(path, found)| base.files.get(path) != Some(&found.hash))
        .map(|(path, found)| FileState {
            path,
            hash: Some(found.hash.clone()),
            size: found.size,
        })
        .collect();
    let gone = |path: &&String| {
        let at = places.of_known(path);
        !listing.files.contains_key(&at)
            && !listing.unknown(&at)
            && left_its_place(space, &listing.files, &at)
    };
    changed.extend(base.files.keys().filter(gone).map(|path| FileState {
        path: path.clone(),
        hash: None,
        size: 0,
    }));
    changed
}

/// Something to write or to remove on the phone, and the name the Mac has for it.
pub(crate) struct Due {
    pub(crate) planned: Planned,
    pub(crate) mac: String,
}

pub(crate) fn planned(
    at: &str,
    known: &str,
    before: Option<String>,
    after: Option<String>,
) -> Planned {
    Planned {
        at: at.to_owned(),
        before,
        after: after.clone(),
        agreed: vec![Agreed::Text {
            path: known.to_owned(),
            hash: after,
        }],
    }
}
