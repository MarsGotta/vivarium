//! Files the conversion would make that are already in the folder with other bytes, and what the
//! author decided about each. Only files the version from before holds can be decided: the author
//! may keep the one that is there, or let the conversion archive it and make the one the bible
//! brings. A file the version cannot put back stops the conversion as it always did.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use unicode_normalization::UnicodeNormalization;
use vivarium_core::{field, split};

use super::record::Record;
use super::render::render;
use super::units::{Make, Unit};
use super::view::{ConflictChoice, ConflictKind, ConflictTexts, MigrationConflict};
use crate::base::names::nfc;
use crate::store;

/// A conflict and where its write is among the units.
pub(crate) struct Found {
    pub(crate) conflict: MigrationConflict,
    /// The file, relative to the space.
    target: String,
    unit: usize,
    write: usize,
}

/// The files each unit would make that are there already, held by the version from before, with other bytes.
pub(crate) fn find(space: &Path, folder: &str, units: &[Unit], record: &Record) -> Vec<Found> {
    let prefix = format!("{folder}/");
    let moved: BTreeSet<String> = units
        .iter()
        .flat_map(|unit| unit.moves.iter().map(|path| nfc(path)))
        .collect();
    let decomposed = prefix.nfd().collect::<String>();
    let held: BTreeSet<String> =
        store::tracked_files(space, &[prefix.as_str(), decomposed.as_str()])
            .unwrap_or_default()
            .into_iter()
            .map(|path| nfc(&path))
            .collect();
    let mut found = Vec::new();
    for (unit, step) in units.iter().enumerate() {
        for (write, made) in step.writes.iter().enumerate() {
            let Some(inside) = made.target.strip_prefix(&prefix) else {
                continue;
            };
            if moved.contains(&nfc(&made.target))
                || matches!(made.make, Make::Existing)
                || !held.contains(&nfc(&made.target))
                || is_the_same(space, folder, units, &made.target, &made.make)
            {
                continue;
            }
            found.push(Found {
                conflict: MigrationConflict {
                    path: inside.to_owned(),
                    name: name_of(space, &made.target, inside),
                    kind: kind_of(inside),
                    choice: record.conflict_choice(inside),
                },
                target: made.target.clone(),
                unit,
                write,
            });
        }
    }
    found
}

/// Whether the file there already has exactly the bytes the conversion would make.
fn is_the_same(space: &Path, folder: &str, units: &[Unit], target: &str, make: &Make) -> bool {
    let held = fs::read(space.join(target));
    matches!((held, render(space, folder, units, target, make)), (Ok(held), Ok(made)) if held == made)
}

fn kind_of(inside: &str) -> ConflictKind {
    if inside.starts_with("roots/") {
        ConflictKind::Root
    } else if inside.starts_with("branches/") {
        ConflictKind::Branch
    } else {
        ConflictKind::Document
    }
}

/// The title the file there has, or else its file name.
fn name_of(space: &Path, target: &str, inside: &str) -> String {
    fs::read_to_string(space.join(target))
        .ok()
        .and_then(|text| field(split(&text).front, "title"))
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| inside.rsplit('/').next().unwrap_or(inside).to_owned())
}

/// Puts what the author decided into the units: a file kept is not made, and a file replaced is
/// archived before the one the bible brings is made.
pub(crate) fn settle(units: &mut [Unit], found: &[Found]) {
    for conflict in found {
        let step = &mut units[conflict.unit];
        match conflict.conflict.choice {
            Some(ConflictChoice::Keep) => step.writes[conflict.write].make = Make::Existing,
            Some(ConflictChoice::UseBible) => step.moves.push(conflict.target.clone()),
            None => {}
        }
    }
}

/// What the file there says and what the conversion would make in its place.
pub(crate) fn texts(
    space: &Path,
    folder: &str,
    units: &[Unit],
    found: &[Found],
    path: &str,
) -> Option<ConflictTexts> {
    let conflict = found.iter().find(|found| found.conflict.path == path)?;
    let made = &units[conflict.unit].writes[conflict.write];
    let current = fs::read(space.join(&conflict.target)).ok()?;
    Some(ConflictTexts {
        current: String::from_utf8_lossy(&current).into_owned(),
        incoming: String::from_utf8_lossy(
            &render(space, folder, units, &made.target, &made.make).ok()?,
        )
        .into_owned(),
    })
}
