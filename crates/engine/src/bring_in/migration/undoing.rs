//! How a conversion is taken back: what each file is restored from, what it made that goes and the version
//! saved after.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use crate::base::error::EngineError;
use crate::base::names::nfc;
use crate::bring_in::migration::before::IGNORED;
use crate::bring_in::migration::{self, Applying};
use crate::store::{self, WriteError, version_names};

/// Whether a conversion may be undone: its journal is whole and its version from before is Vivarium's own.
pub(crate) fn check_undo(
    space: &Path,
    folder: &str,
    applying: &Applying,
) -> Result<(), EngineError> {
    if applying.refused {
        return Err(EngineError::Invalid(
            "the journal of this migration was altered, so nothing is put back".to_owned(),
        ));
    }
    let key = format!("before:{folder}:{}", applying.started_at);
    match &applying.version {
        Some(version) if !store::is_snapshot(space, &key, version) => Err(EngineError::Invalid(
            "the version from before is not one Vivarium made for this migration".to_owned(),
        )),
        _ => Ok(()),
    }
}

/// Saves a named version once the folder is back as it was, over the folders in `scope`.
pub(crate) fn save_version_after_undo(
    space: &Path,
    title: &str,
    key: &str,
    now: &str,
    scope: &[String],
) {
    let files = migration::files_of(space, scope);
    let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
    store::record_snapshot(
        space,
        &format!("«{title}»{}", version_names::GONE_BACK),
        key,
        now,
        &scope,
        &files,
    );
}

/// Puts every file back with the bytes the version from before holds, then removes what the conversion made.
/// A file the author edited since is left as it is and given back in the result.
pub(crate) fn restore(
    store: &mut store::Store,
    space: &Path,
    folder: &str,
    version: &str,
    applying: &Applying,
) -> Result<Vec<String>, EngineError> {
    let mut kept = Vec::new();
    for rel in &applying.before_files {
        if !put_back(store, space, version, applying, rel)? {
            kept.push(rel.clone());
        }
    }
    removals(store, space, folder, version, applying, &mut kept)?;
    Ok(kept)
}

/// Removes what the conversion made, but never a file whose bytes are not the ones the conversion wrote, and
/// never the archived original of a file that could not be put back: both stay, and are given back in `kept`.
pub(crate) fn removals(
    store: &mut store::Store,
    space: &Path,
    folder: &str,
    version: &str,
    applying: &Applying,
    kept: &mut Vec<String>,
) -> Result<(), EngineError> {
    let before: BTreeSet<String> = applying.before_files.iter().map(|rel| nfc(rel)).collect();
    let mut made: Vec<(String, Option<String>)> = Vec::new();
    for unit in &applying.units {
        made.extend(unit.writes.iter().map(|write| (write.target.clone(), None)));
        made.extend(unit.moves.iter().map(|from| {
            (
                migration::destination(&applying.units, folder, from),
                Some(from.clone()),
            )
        }));
    }
    made.sort();
    made.dedup();
    for (rel, from) in made
        .iter()
        .filter(|(rel, _)| !before.contains(rel.as_str()))
    {
        let safe = match from {
            Some(from) => archived_original_is_back(space, version, from, rel, kept),
            None => written_as_made(space, applying, rel),
        };
        if safe {
            remove_made(store, &space.join(rel))?;
        } else if space.join(rel).exists() {
            kept.push(rel.clone());
        }
    }
    for (rel, _) in &made {
        remove_empty_parents(space, rel)?;
    }
    Ok(())
}

/// Whether a file of the conversion is still exactly as the conversion wrote it.
pub(crate) fn written_as_made(space: &Path, applying: &Applying, rel: &str) -> bool {
    fs::read(space.join(rel)).map_or(true, |held| {
        applying.written.get(rel) == Some(&store::hash(&held))
    })
}

/// Whether the original an archived file came from is back in its place with its bytes, so that the archived
/// copy is only a copy.
pub(crate) fn archived_original_is_back(
    space: &Path,
    version: &str,
    from: &str,
    archived: &str,
    kept: &[String],
) -> bool {
    if kept.iter().any(|path| path == from) {
        return false;
    }
    let (Some(bytes), Ok(held)) = (
        store::bytes_of(space, version, &space.join(from)),
        fs::read(space.join(archived)),
    ) else {
        return false;
    };
    held == bytes && fs::read(space.join(from)).is_ok_and(|now| now == bytes)
}

/// One file of the version from before, with the bytes it had. False when the author edited it after the
/// conversion and it was left as it is.
pub(crate) fn put_back(
    store: &mut store::Store,
    space: &Path,
    version: &str,
    applying: &Applying,
    rel: &str,
) -> Result<bool, EngineError> {
    let bytes = store::bytes_of(space, version, &space.join(rel))
        .ok_or_else(|| EngineError::SaveFailed(format!("the version from before has no {rel}")))?;
    let path = space.join(rel);
    match fs::read(&path) {
        Ok(held) if held == bytes => Ok(true),
        Ok(held) if applying.written.get(rel) == Some(&store::hash(&held)) => {
            store.write(&path, &bytes, &store::hash(&held))?;
            Ok(true)
        }
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            bring_back(store, &path, &bytes).map(|()| true)
        }
        Err(error) => Err(error.into()),
    }
}

/// A file that is gone, made again with the bytes it had.
pub(crate) fn bring_back(
    store: &mut store::Store,
    path: &Path,
    bytes: &[u8],
) -> Result<(), EngineError> {
    if let Some(parent) = path.parent() {
        store::create_dir(parent)?;
    }
    Ok(store.create(path, bytes)?)
}

/// A file the conversion made, removed when it is still as it was made.
pub(crate) fn remove_made(store: &mut store::Store, path: &Path) -> Result<(), EngineError> {
    let Ok(held) = fs::read(path) else {
        return Ok(());
    };
    match store.remove(path, &store::hash(&held)) {
        Ok(()) | Err(WriteError::Changed) => Ok(()),
        Err(WriteError::Io(error)) => Err(error.into()),
    }
}

/// The folders a removed file leaves empty, up to the space.
pub(crate) fn remove_empty_parents(space: &Path, rel: &str) -> Result<(), EngineError> {
    let mut dir = space.join(rel).parent().map(Path::to_path_buf);
    while let Some(folder) = dir.filter(|folder| folder != space && folder.starts_with(space)) {
        if !store::remove_empty_dir(&folder)? {
            break;
        }
        dir = folder.parent().map(Path::to_path_buf);
    }
    Ok(())
}

/// The `.gitignore` the first conversion made goes with the last one that is undone, when it is still as it
/// was made and no other conversion is left: the space is as it was. Whether it was removed.
pub(crate) fn remove_the_ignore_it_made(store: &mut store::Store, space: &Path) -> bool {
    let path = space.join(".gitignore");
    let others = space.join(".vivarium/migration").exists();
    let Ok(held) = fs::read(&path) else {
        return false;
    };
    held == IGNORED.as_bytes() && !others && store.remove(&path, &store::hash(&held)).is_ok()
}

/// What the conversion moved from beside its folder (the voice, the guide, a README): it is gone from where
/// it was, and back there when the conversion is undone.
pub(crate) fn moved_from_beside(folder: &str, applying: &Applying) -> Vec<String> {
    let rewritten = applying
        .units
        .iter()
        .flat_map(|unit| &unit.writes)
        .filter(|write| matches!(write.make, migration::Make::Rewrite { .. }))
        .map(|write| &write.target);
    applying
        .archived
        .iter()
        .chain(rewritten)
        .filter(|rel| !rel.starts_with(&format!("{folder}/")))
        .filter(|rel| {
            !applying
                .source
                .as_deref()
                .is_some_and(|source| rel.starts_with(source))
        })
        .flat_map(|rel| {
            // Where it went, in the archive of the whole space, is a file the version after holds.
            [
                rel.clone(),
                migration::destination(&applying.units, folder, rel),
            ]
        })
        .collect()
}
