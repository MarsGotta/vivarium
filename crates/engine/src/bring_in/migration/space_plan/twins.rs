//! Two files that may be the same text: which pairs there are, what the author decided about each and
//! what that does to the works that hold them.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::slug;

use super::discovery::{Found, SourceFile};
use super::naming::{kit_of, stem};
use super::{Duplicate, KitBy, Resolved, SpaceRecord, WorkHow};
use crate::kit::KitData;

/// The text of a file without its front matter, trimmed: what two files are compared by.
fn body_of(text: &str) -> String {
    let parts = vivarium_core::split(text);
    let body = &parts.body[vivarium_core::leading_len(parts.body)..];
    body.trim().to_owned()
}

fn depth(rel: &str) -> usize {
    rel.split('/').count()
}

/// The pairs of files that may be the same text: the same file name, or the same words.
pub(super) fn duplicates_of(found: &[Found], record: &SpaceRecord) -> Vec<Duplicate> {
    let all: Vec<&SourceFile> = found.iter().flat_map(|work| &work.files).collect();
    let mut out = Vec::new();
    for (n, first) in all.iter().enumerate() {
        for second in &all[n + 1..] {
            let same = body_of(&first.text) == body_of(&second.text);
            if !same && slug(&stem(&first.rel)) != slug(&stem(&second.rel)) {
                continue;
            }
            let key = format!("{}|{}", first.rel, second.rel);
            let loose = [first, second]
                .into_iter()
                .filter(|file| depth(&file.rel) == 2)
                .map(|file| file.rel.clone())
                .collect::<Vec<_>>();
            let by_default = match (same, loose.as_slice()) {
                (true, [one]) => Some(one.clone()),
                _ => None,
            };
            out.push(Duplicate {
                first: first.rel.clone(),
                second: second.rel.clone(),
                same,
                decision: SpaceRecord::find(&record.duplicates, &key)
                    .cloned()
                    .or(by_default),
            });
        }
    }
    out
}

/// The files the author leaves out: the one she said, or the loose one when two are the same text.
pub(super) fn left_out_of(duplicates: &[Duplicate]) -> BTreeSet<String> {
    duplicates
        .iter()
        .filter_map(|duplicate| duplicate.decision.clone())
        .filter(|decision| decision != "both")
        .collect()
}

/// The files the author decided against by name, each with the one she kept in its place: a pair whose
/// decision was not only the default of the loose file being left out. Each one is `(kept, archived)`.
pub(super) fn decided_by_name(
    duplicates: &[Duplicate],
    record: &SpaceRecord,
) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for duplicate in duplicates {
        let key = format!("{}|{}", duplicate.first, duplicate.second);
        let Some(said) = SpaceRecord::find(&record.duplicates, &key) else {
            continue;
        };
        for (left, other) in [
            (&duplicate.first, &duplicate.second),
            (&duplicate.second, &duplicate.first),
        ] {
            if said == left {
                pairs.push((other.clone(), left.clone()));
            }
        }
    }
    pairs
}

/// The file she kept of two with one title takes the place of the other in the work that holds it: it is
/// moved into that work's files, and out of the work it was in (a loose file is then no work). Only a work
/// made of a folder holds a place; when neither file is in one, the kept file follows the rules of a loose one.
/// Gives, for each file that took a place, the path of the file whose place it took.
pub(super) fn take_the_place(
    found: &mut Vec<Found>,
    pairs: &[(String, String)],
) -> BTreeMap<String, String> {
    let mut placed = BTreeMap::new();
    for (kept, archived) in pairs {
        let holds = |work: &Found, rel: &String| work.files.iter().any(|file| &file.rel == rel);
        let Some(twin) = found
            .iter()
            .position(|work| work.how == WorkHow::Folder && holds(work, archived))
        else {
            continue;
        };
        let Some(from) = found
            .iter()
            .position(|work| holds(work, kept) && !holds(work, archived))
        else {
            continue;
        };
        let at = found[from].files.iter().position(|file| &file.rel == kept);
        let Some(file) = at.map(|at| found[from].files.remove(at)) else {
            continue;
        };
        found[twin].files.push(file);
        placed.insert(kept.clone(), archived.clone());
        if found[from].files.is_empty() && found[from].how == WorkHow::File {
            found.remove(from);
        }
    }
    placed
}

/// A file she decided against that sits in a work with nothing left to bring in has no work to archive it:
/// the work of the file she kept does.
pub(super) fn hand_over_the_archived(resolved: &mut [Resolved], pairs: &[(String, String)]) {
    for (kept, archived) in pairs {
        let Some(file) = resolved
            .iter()
            .filter(|made| !made.work.included)
            .find_map(|made| made.found.files.iter().find(|file| &file.rel == archived))
            .cloned()
        else {
            continue;
        };
        if let Some(keeper) = resolved
            .iter_mut()
            .find(|made| made.found.files.iter().any(|file| &file.rel == kept))
        {
            keeper.handed.push(file);
        }
    }
}

/// The kit of the work that holds the file a kept one took the place of: a text she kept is of the kind of
/// the texts around the one she put aside, and she is not asked again.
pub(super) fn kit_of_twins(
    found: &[Found],
    pairs: &[(String, String)],
    default: &'static KitData,
    record: &SpaceRecord,
) -> BTreeMap<String, (&'static KitData, KitBy)> {
    let mut out = BTreeMap::new();
    for (kept, archived) in pairs {
        let twin = found
            .iter()
            .find(|work| work.files.iter().any(|file| &file.rel == archived));
        if let Some(work) = twin {
            let (data, by) = kit_of(work, default, record);
            if by != KitBy::Asked {
                out.insert(kept.clone(), (data, by));
            }
        }
    }
    out
}

/// Whether the author has to say which of two files of the same title she keeps: at least one of them is
/// in a work she brings.
pub(super) fn asks_the_author(duplicate: &Duplicate, resolved: &[Resolved]) -> bool {
    let included = |rel: &str| {
        resolved
            .iter()
            .any(|made| made.work.included && made.found.files.iter().any(|file| file.rel == rel))
    };
    included(&duplicate.first) || included(&duplicate.second)
}
