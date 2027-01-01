//! How a path is written on a disk that does not tell case or accents apart.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use unicode_segmentation::UnicodeSegmentation;
use vivarium_core::{composed, normalize_name};

use crate::store::{Directory, EntryKind, aside_target};

/// How a path is written on the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spelling {
    /// Nothing is there under any spelling.
    Absent,
    /// It is there with that name, however its accents are written.
    Exact,
    /// It, or a folder above it, is there in another case.
    Other,
    /// A folder above it could not be read, or is no folder.
    Unknown,
}

/// How `path` is written in the space, read from its folders: a disk that does not tell case or accents apart opens it either way.
pub(crate) fn spelling(space: &Directory, path: &str) -> Spelling {
    let mut found = Spelling::Exact;
    let mut folder = PathBuf::new();
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        let Ok(entries) = space.listing(&folder) else {
            return Spelling::Unknown;
        };
        let (key, written) = (normalize_name(part), composed(part));
        let named = |same: &dyn Fn(&str) -> bool| {
            entries
                .iter()
                .find(|(name, _)| name.to_str().is_some_and(same))
        };
        let entry = named(&|name| composed(name) == written).or_else(|| {
            found = Spelling::Other;
            named(&|name| normalize_name(name) == key)
        });
        match entry {
            None => return Spelling::Absent,
            Some((name, EntryKind::Directory)) => folder.push(name),
            // A file where a folder was holds nothing below it.
            Some((_, EntryKind::File)) if parts.peek().is_some() => return Spelling::Absent,
            Some((_, EntryKind::File)) => {}
            Some((_, EntryKind::Other)) => return Spelling::Unknown,
        }
    }
    found
}

/// Whether nothing is at `path` written so: it is gone, or it is one of `files` by now, in another case. One that a save has moved
/// aside is not gone, even when it could not be put back.
pub(crate) fn left_its_place<T>(
    space: &Directory,
    files: &BTreeMap<String, T>,
    path: &str,
) -> bool {
    match spelling(space, path) {
        Spelling::Absent => !moved_aside(space, path),
        Spelling::Other => {
            let key = normalize_name(path);
            files.keys().any(|listed| normalize_name(listed) == key)
        }
        Spelling::Exact | Spelling::Unknown => false,
    }
}

/// Whether the file of `path` is in its folder under the name a save moves it aside to.
fn moved_aside(space: &Directory, path: &str) -> bool {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let name = normalize_name(name);
    let is_it =
        |entry: &str| aside_target(entry).is_some_and(|target| normalize_name(target) == name);
    space.listing(Path::new(folder)).is_ok_and(|entries| {
        entries
            .iter()
            .any(|(entry, _)| entry.to_str().is_some_and(is_it))
    })
}

/// Whether a file is truly not there: every folder above it could be read, and none holds it under any spelling.
pub(crate) fn gone(space: &Directory, path: &str) -> bool {
    spelling(space, path) == Spelling::Absent
}

/// The longest a name can be, in bytes of UTF-8, and the longest a path inside a space. The rest of what a disk takes, 1023
/// bytes, is left for the folder the space is in.
pub(crate) const NAME_MOST: usize = 255;

/// The start of `text` that fits in `most` bytes, cut between characters as she reads them.
pub(crate) fn fit(text: &str, most: usize) -> &str {
    let mut end = 0;
    for (at, grapheme) in text.grapheme_indices(true) {
        if at + grapheme.len() > most {
            break;
        }
        end = at + grapheme.len();
    }
    &text[..end]
}
