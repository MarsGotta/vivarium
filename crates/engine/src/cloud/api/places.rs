//! Where the passages of a question stand in the text of a branch, block by block and with each version in them, so that the
//! screens draw the two where the passage is without looking for its words.

use std::path::Path;

use vivarium_core::{Document, Joined};

use super::naming::branch_of;
use super::questions::{Seen, blob};
use crate::cloud::payload::CloudPlace;
use crate::cloud::places::{Span, blocks_in, other_text, spans};
use crate::cloud::{self, QuestionKind};
use crate::store::{self, Directory};
use crate::tree;

fn place(seen: &Seen, current: &str, span: &Span, other: &str, verse: bool) -> Option<CloudPlace> {
    let held = blocks_in(current.get(span.bytes.clone())?, verse);
    let other = blocks_in(other, verse);
    let (first, second) = match seen.turned {
        true => (other, held),
        false => (held, other),
    };
    Some(CloudPlace {
        from: u32::try_from(span.blocks.start).ok()?,
        to: u32::try_from(span.blocks.end).ok()?,
        first,
        second,
        written: span.written,
    })
}

fn joined_of(root: &Path, seen: &Seen) -> Option<Joined> {
    let question = &seen.question;
    let ours = blob(root, question.ours.as_ref())?;
    let theirs = blob(root, question.theirs.as_ref())?;
    let base = blob(root, question.base.as_ref());
    cloud::texts(&question.path, base.as_deref(), &ours, &theirs)
}

/// Where the passages of the question stand. Nothing when one of them cannot be shown in the text: the file is no branch, the
/// question is no passage of it, or a passage is in its data.
pub(super) fn of(root: &Path, seen: &Seen) -> Vec<CloudPlace> {
    if seen.question.kind != QuestionKind::Passages {
        return Vec::new();
    }
    found(root, seen).unwrap_or_default()
}

fn found(root: &Path, seen: &Seen) -> Option<Vec<CloudPlace>> {
    let (work, branch) = branch_of(&seen.path)?;
    let bytes = Directory::open(root)
        .ok()?
        .read(Path::new(&seen.path))
        .ok()?;
    let current = String::from_utf8(bytes).ok()?;
    let joined = joined_of(root, seen)?;
    let verse = tree::is_verse(&root.join(work), branch);
    let document = Document::parse_as(current.clone(), verse);
    let placed = joined.places_in(&current);
    let body = current.len() - document.body().len();
    if placed.iter().any(|passage| passage.range.start < body) {
        return None;
    }
    // The file holds what the device that asked had: the other version is the one to put in its place.
    let says: Vec<String> = joined
        .passages()
        .iter()
        .map(|passage| passage.theirs.clone())
        .collect();
    spans(&document, &placed)
        .iter()
        .map(|span| {
            place(
                seen,
                &current,
                span,
                &other_text(&current, span, &placed, &says),
                verse,
            )
        })
        .collect()
}

/// When the version of this device was made: the first one of the history that holds the file as it is. The history is this
/// space's own, so a version that came from elsewhere says when it was made there.
pub(super) fn made_at(root: &Path, seen: &Seen) -> Option<u32> {
    if seen.question.kind != QuestionKind::Passages {
        return None;
    }
    let id = seen.versions()[0]?;
    let log = [
        "log",
        "--raw",
        "--no-abbrev",
        "--format=%ct",
        "--no-show-signature",
        "-n",
        "200",
        "HEAD",
    ];
    let told = store::cloud_git(root).read(&log, &[seen.question.path.as_str()])?;
    made_in(&String::from_utf8_lossy(&told), id)
}

/// The oldest time of a raw log whose change left the file as `id`.
fn made_in(log: &str, id: &str) -> Option<u32> {
    let (mut at, mut found) = (None, None);
    for line in log.lines().filter(|line| !line.is_empty()) {
        match line.strip_prefix(':') {
            None => at = line.trim().parse::<u32>().ok(),
            Some(change) if change.split_whitespace().nth(3) == Some(id) => found = at,
            Some(_) => {}
        }
    }
    found
}
