//! How the conversion is done, unit by unit: the originals go to the archive and the files are made
//! through the store. A unit done in part is done again, and what it already made is left as it is.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use super::render::render;
use super::units::{Make, Unit, Write, destination};
use super::view::MigrationProblem;
use crate::roots;
use crate::store::{self, Store, layout};

/// What a unit did the time it ran.
#[derive(Default)]
pub(crate) struct Did {
    pub(crate) created: Vec<String>,
    pub(crate) archived: Vec<String>,
    /// The hash of every file the unit has made, as it made it.
    pub(crate) written: Vec<(String, String)>,
}

/// Does the unit, finding what an earlier run of it already did and leaving that as it is.
pub(crate) fn run(
    store: &mut Store,
    space: &Path,
    folder: &str,
    units: &[Unit],
    unit: &Unit,
) -> Result<Did, MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let mut did = Did::default();
    for original in &unit.moves {
        let from = space.join(original);
        let to = space.join(destination(units, folder, original));
        if fs::symlink_metadata(&from).is_ok()
            && !replaced_already(space, folder, units, unit, original)
        {
            store.archive(&from, &to).map_err(failed)?;
            remove_emptied_folders(space, folder, original);
            did.archived.push(original.clone());
        }
    }
    for write in unit.writes.iter().filter(|write| write.make.makes_a_file()) {
        make(store, space, folder, units, write, &mut did)?;
    }
    Ok(did)
}

/// Removes the folders an archived original left empty, from the one it was in up to, but not including,
/// the work's own folder or the space. A folder with anything in it stays.
fn remove_emptied_folders(space: &Path, folder: &str, original: &str) {
    let mut dir = Path::new(original).parent();
    while let Some(rel) = dir {
        if rel.as_os_str().is_empty() || rel == Path::new(folder) {
            break;
        }
        if !matches!(store::remove_empty_dir(&space.join(rel)), Ok(true)) {
            break;
        }
        dir = rel.parent();
    }
}

/// Whether a file the unit replaces was already archived by an earlier run, which then made the file
/// that stands in its place: the file there now is the new one and must not follow the old one.
fn replaced_already(
    space: &Path,
    folder: &str,
    units: &[Unit],
    unit: &Unit,
    original: &str,
) -> bool {
    unit.writes.iter().any(|write| write.target == original)
        && fs::symlink_metadata(space.join(destination(units, folder, original))).is_ok()
}

/// Makes one file, unless an earlier run already made it exactly so.
fn make(
    store: &mut Store,
    space: &Path,
    folder: &str,
    units: &[Unit],
    write: &Write,
    did: &mut Did,
) -> Result<(), MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let bytes = render(space, folder, units, &write.target, &write.make).map_err(failed)?;
    let bytes = in_the_new_format(folder, write, bytes);
    let path = space.join(&write.target);
    if let Make::Rewrite { base, .. } = &write.make {
        return rewrite_in_place(store, &path, &bytes, (write, base), did);
    }
    made_new(store, &path, &bytes, write, did)?;
    keep_the_time(space, folder, units, write);
    Ok(())
}

/// A root the conversion makes is born in the new format, like any other new root.
fn in_the_new_format(folder: &str, write: &Write, bytes: Vec<u8>) -> Vec<u8> {
    let inside = write
        .target
        .strip_prefix(folder)
        .and_then(|rest| rest.strip_prefix('/'));
    let root = inside.is_some_and(|path| layout::is_root_file(Path::new(path)));
    match std::str::from_utf8(&bytes) {
        Ok(text) if root && matches!(write.make, Make::Root { .. }) => {
            roots::new_format(text).into_bytes()
        }
        _ => bytes,
    }
}

/// A branch made of a file of hers has the day that file was last changed, as a copy that keeps its times
/// would: what the conversion made is not what she changed last. A branch with no text of its own (a part the
/// guide lists) has the day of the file it was derived from.
fn keep_the_time(space: &Path, folder: &str, units: &[Unit], write: &Write) {
    let (Make::Compose { source, .. } | Make::Part { source, .. }) = &write.make else {
        return;
    };
    let Ok(modified) = read_source_path(space, folder, units, source)
        .and_then(fs::metadata)
        .and_then(|meta| meta.modified())
    else {
        return;
    };
    store::keep_the_time(&space.join(&write.target), modified);
}

/// Where a source is now: where it was, or in the archive when it has been moved.
fn read_source_path(
    space: &Path,
    folder: &str,
    units: &[Unit],
    source: &str,
) -> io::Result<std::path::PathBuf> {
    let there = space.join(source);
    if fs::symlink_metadata(&there).is_ok() {
        return Ok(there);
    }
    Ok(space.join(destination(units, folder, source)))
}

/// A file the conversion makes: already there exactly so, or not there and made; anything else is in the way.
fn made_new(
    store: &mut Store,
    path: &Path,
    bytes: &[u8],
    write: &Write,
    did: &mut Did,
) -> Result<(), MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    match fs::read(path) {
        Ok(held) if held == bytes => {
            did.written.push((write.target.clone(), store::hash(&held)));
            Ok(())
        }
        Ok(_) => Err(MigrationProblem::Conflict),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                store::create_dir(parent).map_err(failed)?;
            }
            store.create(path, bytes).map_err(failed)?;
            did.created.push(write.target.clone());
            did.written.push((write.target.clone(), store::hash(bytes)));
            Ok(())
        }
        Err(error) => Err(failed(error)),
    }
}

/// Whether a path of the conversion goes through a link: a folder of the space that is a link would send
/// what the conversion writes or archives outside the folder.
fn through_link(space: &Path, rel: &str) -> bool {
    let mut at = space.to_path_buf();
    Path::new(rel).components().any(|part| {
        at.push(part);
        fs::symlink_metadata(&at).is_ok_and(|meta| meta.file_type().is_symlink())
    })
}

/// Puts the text with its links where they are now over the file of hers it was made from. A file she
/// changed since it was planned is left as it is.
fn rewrite_in_place(
    store: &mut Store,
    path: &Path,
    bytes: &[u8],
    (write, base): (&Write, &str),
    did: &mut Did,
) -> Result<(), MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let held = fs::read(path).map_err(failed)?;
    if held == bytes {
        did.written.push((write.target.clone(), store::hash(bytes)));
    } else if store::hash(&held) == base {
        store
            .write(path, bytes, base)
            .map_err(|_| MigrationProblem::Conflict)?;
        did.written.push((write.target.clone(), store::hash(bytes)));
    }
    Ok(())
}

/// Whether the conversion cannot go through as planned: a file it would make is already there and is not the
/// original it replaces, or something it writes or archives would go through a link.
pub(crate) fn conflicts(space: &Path, units: &[Unit]) -> bool {
    let moved: BTreeSet<&str> = units
        .iter()
        .flat_map(|unit| unit.moves.iter().map(String::as_str))
        .collect();
    let in_the_way = units.iter().flat_map(|unit| &unit.writes).any(|write| {
        !moved.contains(write.target.as_str())
            && !matches!(write.make, Make::Rewrite { .. })
            && write.make.makes_a_file()
            && fs::symlink_metadata(space.join(&write.target)).is_ok()
    });
    in_the_way
        || units.iter().any(|unit| {
            unit.to.iter().any(|to| through_link(space, to))
                || unit
                    .writes
                    .iter()
                    .any(|write| through_link(space, &write.target))
        })
}
