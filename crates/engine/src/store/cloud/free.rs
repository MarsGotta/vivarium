//! Whether the disk has room for what a join writes. What the copy brings can be left out, kept beside or asked about, but one
//! thing in it never stops everything else. No link is followed here, in the path or above it.

use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Component, Path, PathBuf};

use super::super::Directory;
use super::super::git::Git;
use super::both::beside;
use super::join::Side;
use super::unwritten::{Disk, unwritten};
use vivarium_core::normalize_name;

/// The longest a name can be, in bytes of UTF-8, and the longest a path inside a space. The rest of what a disk takes, 1023
/// bytes, is left for the folder the space is in.
pub(crate) const NAME_MOST: usize = 255;
const PATH_MOST: usize = 767;
/// The longest the way to a space's folder can be, so that every path inside it can be written.
pub(crate) const ROOT_MOST: usize = 1023 - PATH_MOST - 1;

/// Whether devices write a file at `path`. It depends on the path alone, so that every device and every place give the same
/// answer for ever: what one holds that is longer stays where it is and in the copy, no other writes it, and none takes it for
/// deleted.
pub(crate) fn holds(path: &str) -> bool {
    path.len() <= PATH_MOST && path.split('/').all(|name| name.len() <= NAME_MOST)
}

/// How much of `path` is in the way: the way down to the first thing that is there and is no folder, or the whole path when
/// something is there under its name, or under any spelling of it the volume takes for the same. None when it is free.
fn blocked<'a>(root: &Path, path: &'a str) -> Option<&'a str> {
    let inside = Path::new(path).components();
    if !inside
        .into_iter()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return Some(path);
    }
    let ends = path.match_indices('/').map(|(at, _)| at);
    for end in ends.chain([path.len()]) {
        let way = &path[..end];
        match found_however_spelled(root, way) {
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::InvalidFilename
                ) =>
            {
                return None;
            }
            Ok(found) if found.is_dir() && end < path.len() => {}
            _ => return Some(way),
        }
    }
    None
}

/// What is at `way`, under that name or one spelled another way in its case or its accents. The store makes no second spelling
/// of a name on any volume, so one that tells them apart is asked as one that does not.
fn found_however_spelled(root: &Path, way: &str) -> io::Result<std::fs::Metadata> {
    let mut at = root.to_path_buf();
    for name in way.split('/') {
        let exact = at.join(name);
        at = match std::fs::symlink_metadata(&exact) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                spelled_in(&at, name).unwrap_or(exact)
            }
            _ => exact,
        };
    }
    std::fs::symlink_metadata(at)
}

/// The entry of `folder` that is `name` spelled another way.
fn spelled_in(folder: &Path, name: &str) -> Option<PathBuf> {
    let wanted = normalize_name(name);
    let mut entries = std::fs::read_dir(folder).ok()?.flatten();
    entries
        .find(|entry| normalize_name(&entry.file_name().to_string_lossy()) == wanted)
        .map(|entry| entry.path())
}

/// Whether nothing is there, and every folder on the way is one or is yet to be made.
pub(super) fn free(root: &Path, path: &str) -> bool {
    holds(path) && blocked(root, path).is_none()
}

/// What the volume knows the thing at `path` by, whatever the spelling it is asked by: none when the way there goes through
/// anything but folders.
pub(crate) fn identity_at(root: &Path, path: &str) -> Option<(u64, u64)> {
    let way = blocked(root, path)?;
    let found = found_however_spelled(root, way).ok()?;
    (way == path).then(|| (found.dev(), found.ino()))
}

/// Whether what the disk holds at a side of a join is what the join read of it or what it writes there. A file the join takes
/// away may already be the one it writes under another spelling of the same name. The landing and the join's own last look
/// both ask this, so they cannot disagree.
pub(crate) fn as_expected(space: &Directory, side: &Side, writes: &[Side]) -> bool {
    let root = space.path();
    // One the disk cannot hold is not written at all.
    if side.carried {
        return true;
    }
    let disk = Disk::of(space, &side.path);
    // What is there and cannot be read, such as a link, is found by the landing itself, which keeps note of it.
    if disk == Disk::Other || disk.says(side.was.as_ref()) || disk.says(side.now.as_ref()) {
        return true;
    }
    // One this device could not write, with what it had then still there.
    let waiting = unwritten(root).unwrap_or_default();
    let git = Git::new(root);
    if (waiting.get(&side.path)).is_some_and(|waits| waits.still(&git, &disk) == Some(true)) {
        return true;
    }
    let now = space.read(Path::new(&side.path)).ok();
    taken_under_another_name(root, side, now.as_ref(), writes)
}

/// Whether what is there is the file the join takes away, met under the other spelling of its name.
fn taken_under_another_name(
    root: &Path,
    side: &Side,
    now: Option<&Vec<u8>>,
    writes: &[Side],
) -> bool {
    let same_file = |other: &&Side| {
        let here = identity_at(root, &side.path);
        here.is_some() && identity_at(root, &other.path) == here
    };
    let mut others = writes.iter().filter(|other| other.path != side.path);
    match (&side.was, &side.now) {
        // New here, and found: the file the join takes away, not yet under its new name.
        (None, _) => others.any(|other| other.now.is_none() && same_file(&other)),
        (_, None) => others.any(|other| other.now.as_ref() == now && same_file(&other)),
        _ => false,
    }
}

/// The names to try for a file beside the one at `path`. What is in the way, the file itself or something above it, on the
/// disk or in what the join holds (`above`), is what gets the new name, and the rest of the way stays under it. When every name
/// with a number is taken, names with two follow: one entry of the copy never stops the others for want of a name.
pub(crate) fn beside_free<'a>(
    root: &Path,
    path: &'a str,
    above: Option<&'a str>,
) -> impl Iterator<Item = String> + 'a {
    let on_disk = blocked(root, path).unwrap_or(path);
    let taken = above
        .filter(|way| way.len() < on_disk.len())
        .unwrap_or(on_disk);
    let rest = &path[taken.len()..];
    let again = beside(taken).flat_map(|name| beside(&name).collect::<Vec<_>>());
    beside(taken)
        .chain(again)
        .map(move |name| format!("{name}{rest}"))
}
