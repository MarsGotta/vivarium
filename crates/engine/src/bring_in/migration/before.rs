//! The version saved before a conversion, and which files it has to hold.

use std::collections::BTreeSet;
use std::path::Path;

use crate::bring_in::migration;
use crate::store::{self, version_names};

/// What git never needs to hold of an author's space: the finder's litter, lock files and the caches
/// Vivarium rebuilds (its index). What else lives under `.vivarium/` is hers and is versioned.
pub(crate) const IGNORED: &str =
    ".DS_Store\n*.sqlite\n*.sqlite-journal\n*.sqlite-wal\n*.sqlite-shm\nlock\n*.lock\n";

/// The first version of a space that is brought in holds every file of the author, with a `.gitignore`
/// for what is not hers to keep. Taken once: a later call finds it already made.
pub(crate) fn track_the_space(
    space: &Path,
    started_at: &str,
    kept_hidden: &[String],
) -> Option<String> {
    store::create_if_absent(&space.join(".gitignore"), IGNORED.as_bytes()).ok()?;
    let listed: Vec<String> = store::tracked_files(space, &[])?
        .into_iter()
        .filter(|rel| tracked_by_the_first_version(rel, kept_hidden))
        .collect();
    let files: Vec<store::SavedFile> = listed
        .iter()
        .filter_map(|rel| {
            let path = space.join(rel);
            let meta = std::fs::symlink_metadata(&path).ok()?;
            let bytes = if meta.is_file() {
                std::fs::read(&path).ok()?
            } else {
                return None;
            };
            Some(store::SavedFile::new(&path, bytes))
        })
        .collect();
    let scope: BTreeSet<String> = listed
        .iter()
        .map(|rel| match rel.split_once('/') {
            Some((top, _)) => format!("{top}/"),
            None => rel.clone(),
        })
        .collect();
    let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
    store::record_snapshot(
        space,
        version_names::BEFORE_SPACE,
        "before:space",
        started_at,
        &scope,
        &files,
    )
}

/// The hidden folders the kit says the author keeps her lists in, each ending in `/`: they are hers, and
/// go into the first version whole (what is ignored, such as a lock file, stays out).
pub(crate) fn hidden_folders(files: &[String]) -> Vec<String> {
    files
        .iter()
        .filter_map(|file| file.rsplit_once('/'))
        .filter(|(dir, _)| dir.split('/').any(|part| part.starts_with('.')))
        .map(|(dir, _)| format!("{dir}/"))
        .collect()
}

/// Whether a file of the space goes into its first version: nothing hidden (a key, an editor's settings)
/// except the files the kit says the author keeps in a hidden folder, and at the top of the space only the
/// Markdown and the space's own settings, never a stray file.
pub(crate) fn tracked_by_the_first_version(rel: &str, kept_hidden: &[String]) -> bool {
    let hidden = rel.split('/').any(|part| part.starts_with('.'));
    if hidden {
        return rel == ".gitignore"
            || kept_hidden
                .iter()
                .any(|kept| rel.contains(&format!("/{kept}")));
    }
    rel.contains('/') || rel.ends_with(".md") || rel.ends_with(".yml")
}

/// Saves the named version of the folder as it is, before anything is converted.
pub(crate) fn save_version_before(
    space: &Path,
    folder: &str,
    source: Option<&str>,
    title: &str,
    started_at: &str,
    kept_hidden: &[String],
) -> Option<String> {
    track_the_space(space, started_at, kept_hidden)?;
    let scope = migration::scope_of(folder, source);
    let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
    store::record_snapshot(
        space,
        &format!("{}«{title}»", version_names::BEFORE_BRING_IN),
        &format!("before:{folder}:{started_at}"),
        started_at,
        &scope,
        &migration::files_of(space, &migration::scope_of(folder, source)),
    )
}

/// Every file the conversion may move: the ones in the folder it converts, and the originals it moves from
/// beside it (the author's voice and guide, a README), which are put back too when it is undone.
pub(crate) fn before_files_of(
    space: &Path,
    folder: &str,
    source: Option<&str>,
    units: &[migration::Unit],
) -> Vec<String> {
    let mut files: Vec<String> = migration::files_of(space, &migration::scope_of(folder, source))
        .iter()
        .filter_map(|file| migration::relative_to(space, file))
        .collect();
    let inside = |rel: &str| {
        rel.starts_with(&format!("{folder}/"))
            || source.is_some_and(|source| rel.starts_with(source))
    };
    let rewritten = units
        .iter()
        .flat_map(|unit| &unit.writes)
        .filter(|write| matches!(write.make, migration::Make::Rewrite { .. }))
        .map(|write| &write.target);
    for rel in units.iter().flat_map(|unit| &unit.moves).chain(rewritten) {
        if !inside(rel) && space.join(rel).is_file() && !files.contains(rel) {
            files.push(rel.clone());
        }
    }
    files
}
