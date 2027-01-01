//! What the author can do about a finding of the project health: keep a repeated alias in one root,
//! and bring back a work document from the versions. Both write through the store.

use std::path::{Path, PathBuf};

use vivarium_core::{RootHeader, normalize_name, split};

use crate::base::error::EngineError;
use crate::roots::root_files;
use crate::store::{self, Directory};

/// What a root of the work says about the alias being resolved.
pub(crate) enum Declares {
    /// It does not declare the alias, or cannot be read as a root.
    No,
    /// It declares the alias and is the root that keeps it.
    Keeps,
    /// It declares the alias and must lose it: the file as it should become, and the hash it was read at.
    Loses(String, String),
}

/// What the root at `id` does with `wanted`, an alias in its folded form, when `keep` is the root that keeps it.
pub(crate) fn declaration(
    directory: &Directory,
    id: &Path,
    wanted: &str,
    keep: &str,
) -> Result<Declares, EngineError> {
    let bytes = directory.read(id)?;
    let Ok(source) = String::from_utf8(bytes.clone()) else {
        return Ok(Declares::No);
    };
    let parts = split(&source);
    let Some(header) = RootHeader::read(parts.front) else {
        return Ok(Declares::No);
    };
    let declared: Vec<String> = header
        .aliases()
        .into_iter()
        .filter(|name| normalize_name(name.trim()) == wanted)
        .collect();
    if declared.is_empty() {
        return Ok(Declares::No);
    }
    if id.to_str() == Some(keep) {
        return Ok(Declares::Keeps);
    }
    let mut front = parts.front.to_owned();
    for name in &declared {
        front = RootHeader::read(&front)
            .and_then(|header| header.without_alias(name))
            .ok_or_else(|| {
                EngineError::Invalid("the alias cannot be removed from that root".into())
            })?;
    }
    Ok(Declares::Loses(
        format!("{}{front}{}", parts.bom, parts.body),
        store::hash(&bytes),
    ))
}

/// A root that must lose the alias: its id, its new bytes and the hash it was read at.
pub(crate) type Loss = (PathBuf, String, String);

/// Whether `keep` declares the alias, and the roots that must lose it, each with its new bytes and the hash it was read at.
pub(crate) fn declarations(
    directory: &Directory,
    wanted: &str,
    keep: &str,
) -> Result<(bool, Vec<Loss>), EngineError> {
    let mut kept = false;
    let mut edits = Vec::new();
    for file in root_files(directory.path())? {
        let Ok(id) = file.strip_prefix(directory.path()).map(Path::to_path_buf) else {
            continue;
        };
        match declaration(directory, &id, wanted, keep)? {
            Declares::No => {}
            Declares::Keeps => kept = true,
            Declares::Loses(next, base) => edits.push((id, next, base)),
        }
    }
    Ok((kept, edits))
}
