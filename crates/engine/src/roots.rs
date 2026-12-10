//! The roots of a work and the work document that says where it stands.

mod concepts;

pub(crate) use concepts::{
    OpenRoot, agent_root, agent_roots, catalogue, create, preview, review_graph, root_files,
};

use std::fs;
use std::path::Path;

use vivarium_core::split;

use crate::payload::WhereWeAre;
use crate::store::{self, Stamp};

/// The file at the root of a work that says where the work stands.
const WHERE_WE_ARE: &str = "where-we-are.md";

/// The prose of "Dónde estamos" as the file holds it, after its front matter.
pub(crate) fn where_we_are_prose(work: &store::Directory) -> Option<String> {
    let source = String::from_utf8(work.read(Path::new(WHERE_WE_ARE)).ok()?).ok()?;
    work.is_current().then(|| split(&source).body.to_owned())
}

/// What "Dónde estamos" says and how it came to say it, or none when the work has no such file or
/// it says nothing.
///
/// It was written by a cycle close only while the file is the one the last version that changed it
/// saved, and that version is a finished close. Otherwise it was edited, on the day of that version
/// when the file is as the version saved it, and on the day the file changed when it has changed since
/// (or no version holds it).
pub(crate) fn where_we_are(space: &Path, work: &Path) -> Option<WhereWeAre> {
    let file = work.join(WHERE_WE_ARE);
    let bytes = fs::read(&file).ok()?;
    let text = split(std::str::from_utf8(&bytes).ok()?)
        .body
        .trim()
        .to_owned();
    if text.is_empty() {
        return None;
    }
    let saved = file
        .strip_prefix(space)
        .ok()
        .and_then(|inside| store::last_saved(space, inside))
        .filter(|saved| saved.bytes == bytes);
    let (closed, at) = match saved {
        Some(saved) => (saved.is_close(), saved.committed),
        None => (false, Stamp::of(&file).ok()?.seconds()),
    };
    Some(WhereWeAre { text, closed, at })
}
