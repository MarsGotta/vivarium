//! Bringing in the whole author space: the plan that says which works the folder holds, with the kit and
//! the name each one gets and the name of the space, what the author decides in it, and the conversion
//! of the works made of texts, which goes through the same journal as any other.

use std::path::Path;

use crate::base::error::EngineError;
use crate::bring_in::migration::{self, MigrationProblem, Resolved};
use crate::store;

pub(crate) fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

/// A name of a space or a work as the author writes it: one line of at most `most` characters.
pub(crate) fn clean(name: &str, most: usize) -> Result<String, EngineError> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > most || name.chars().any(char::is_control) {
        return Err(invalid("that is not a name"));
    }
    Ok(name)
}

/// The README of a folder the works came out of describes a place that is not there any more: it goes to the
/// archive of the first work that came out of that folder.
pub(crate) fn archive_the_readmes(space: &Path, works: &mut [(&Resolved, Vec<migration::Unit>)]) {
    let mut done: Vec<String> = Vec::new();
    for (made, units) in works.iter_mut() {
        let Some((dir, _)) = made.work.source.rsplit_once('/') else {
            continue;
        };
        let readme = format!("{dir}/README.md");
        if done.contains(&readme) || !space.join(&readme).is_file() {
            continue;
        }
        done.push(readme.clone());
        units.insert(
            0,
            migration::Unit {
                label: format!("Archivado · {readme}"),
                to: vec![format!("archive/{readme}")],
                moves: vec![readme],
                writes: Vec::new(),
            },
        );
    }
}

/// The files of hers that stay and point at something these works move follow it: their links are made once
/// every work is known, and go in the journal of the first one.
pub(crate) fn relink_the_space(
    space: &Path,
    novels: &[&str],
    works: &mut [(&Resolved, Vec<migration::Unit>)],
) {
    let all: Vec<migration::Unit> = works.iter().flat_map(|(_, units)| units.clone()).collect();
    let mut files = Vec::new();
    migration::collect_markdown(space, "", "", &mut files);
    // A folder that is brought in on its own keeps its originals as they are until it is.
    files.retain(|file| {
        !novels
            .iter()
            .any(|novel| file.starts_with(&format!("{novel}/")))
    });
    let made = migration::relinks(space, "", &files, &all);
    if let Some((_, units)) = works.first_mut() {
        units.extend(made);
    }
}

/// Why the works cannot be made: a path that is not a plain path inside the space, a file in the way, or a
/// space that keeps no versions to go back to.
pub(crate) fn cannot_be_made(
    space: &Path,
    works: &[(&Resolved, Vec<migration::Unit>)],
) -> Option<MigrationProblem> {
    let plain = |made: &Resolved| {
        migration::inside(space, &made.work.id)
            && made
                .moves()
                .iter()
                .all(|from| migration::inside(space, from))
    };
    if works
        .iter()
        .any(|(made, units)| !plain(made) || migration::conflicts(space, units))
    {
        return Some(MigrationProblem::Conflict);
    }
    (!works.is_empty() && !store::keeps(space)).then_some(MigrationProblem::NoVersions)
}
