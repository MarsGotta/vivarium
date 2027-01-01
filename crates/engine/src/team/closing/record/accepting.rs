//! What accepting a card writes, over the file as it is now, and how it is written.

use std::io;
use std::path::Path;

use vivarium_core::{
    Move, add_practice_entry, new_practice_log, quoted_body_range, read_moves, same_name, split,
    with_breaks_of, with_moves,
};

use super::{Target, makes_a_root, section_target, source};
use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::roots::{self, WHERE_WE_ARE, undo};
use crate::store::{self, Directory, Store};
use crate::team::closing::record;
use crate::team::payload::{CloseKind, CloseProposal};
use crate::voice;

/// What accepting a proposal would write, and the hash of what the file holds now.
pub(super) fn accepted_write(
    (work, branch): (&Directory, &str),
    proposal: &CloseProposal,
    target: Option<&Target>,
    edited: Option<&str>,
    at: &str,
) -> Result<(String, Option<String>), EngineError> {
    let day = at.get(..10).unwrap_or(at);
    match (&proposal.voice, proposal.kind) {
        (Some(change), _) => voice::accepted(
            &voice::space_of(work)?,
            (&proposal.replacement, &proposal.quote),
            change,
            edited,
            day,
        ),
        (None, CloseKind::Practice) => accepted_practice(work, proposal, edited, day),
        (None, CloseKind::Function) => accepted_function(work, proposal, edited),
        (None, CloseKind::Discovery) => {
            record::discovered::accepted(work, branch, proposal, edited)
        }
        (None, _) => accepted_text(work, proposal, target, edited).map(|(text, base)| {
            if proposal.kind != CloseKind::Root || !makes_a_root(&proposal.target) {
                return (text, base);
            }
            let text = roots::stamp_verified(&text, at);
            // Only a root the proposal makes is born in the new format. One that is there is converted
            // by her own saves, which keep a version first.
            if base.is_none() && proposal.target.starts_with("roots/") {
                (roots::new_format(&text), base)
            } else {
                (text, base)
            }
        }),
    }
}

/// Writes an accepted proposal through the store: into the voice, or into the work.
pub(super) fn write_decided(
    store: &mut Store,
    work: &Directory,
    proposal: &CloseProposal,
    text: &str,
    base: Option<&str>,
) -> Result<(), EngineError> {
    if let Some(change) = &proposal.voice {
        return voice::write_accepted(store, work, change, text, base);
    }
    if proposal.kind == CloseKind::Practice {
        return write_practice(store, work, proposal, text, base);
    }
    if base.is_none() && proposal.quote.is_empty() && makes_a_root(&proposal.target) {
        // A root the proposal makes: its folder may not be there yet.
        store.create_inside(work, Path::new(&proposal.target), text.as_bytes(), true)?;
        return Ok(());
    }
    keep_pre_image(store, work, proposal, text, base);
    Ok(store.write_proposal(work, Path::new(&proposal.target), text.as_bytes(), base)?)
}

/// Writes an accepted entry of the practice log into the author space.
fn write_practice(
    store: &mut Store,
    work: &Directory,
    proposal: &CloseProposal,
    text: &str,
    base: Option<&str>,
) -> Result<(), EngineError> {
    let space = voice::space_of(work)?;
    let path = Path::new(&proposal.target);
    match base {
        Some(base) => store.write_in(&space, path, text.as_bytes(), base)?,
        None => store.create_inside(&space, path, text.as_bytes(), true)?,
    }
    Ok(())
}

/// Keeps what the file holds now, so that the acceptance can be taken back. Without a pre-image the
/// acceptance stands; it just cannot be taken back.
fn keep_pre_image(
    store: &mut Store,
    work: &Directory,
    proposal: &CloseProposal,
    text: &str,
    base: Option<&str>,
) {
    let Some(base) = base else {
        return;
    };
    let Ok(before) = work.read(Path::new(&proposal.target)) else {
        return;
    };
    let Ok(before) = String::from_utf8(before) else {
        return;
    };
    if store::hash(before.as_bytes()) == base {
        undo::keep(
            store,
            work,
            &proposal.id,
            &proposal.target,
            &before,
            &store::hash(text.as_bytes()),
        )
        .noted("roots", "undo-not-kept");
    }
}

fn accepted_text(
    work: &Directory,
    proposal: &CloseProposal,
    target: Option<&Target>,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    if target == Some(&Target::NewRoot) {
        return new_root_text(work, proposal, edited);
    }
    let current =
        source(work, &proposal.target, proposal.kind == CloseKind::Plan).map_err(|error| {
            match error {
                EngineError::Invalid(_) | EngineError::NotFound(_) => {
                    EngineError::ExternalEditConflict
                }
                other => other,
            }
        })?;
    let replacement = edited.unwrap_or(&proposal.replacement);
    let Some(mut source) = current else {
        return if target == Some(&Target::Missing) {
            Ok((format!("---\ntype: State\n---\n\n{replacement}\n"), None))
        } else {
            Err(EngineError::ExternalEditConflict)
        };
    };
    let base = store::hash(source.as_bytes());
    let state = proposal.target == WHERE_WE_ARE && proposal.kind != CloseKind::Plan;
    let range = quoted_body_range(&source, &proposal.quote, state)
        .ok_or(EngineError::ExternalEditConflict)?;
    let body = split(&source).body;
    let (section, actual) = if state {
        (None, Target::State)
    } else {
        section_target(body, range.start - (source.len() - body.len()))
    };
    if !still_there(proposal, section.as_deref(), &actual, target) {
        return Err(EngineError::ExternalEditConflict);
    }
    let words = with_breaks_of(&source, replacement);
    source.replace_range(range, &words);
    Ok((source, Some(base)))
}

/// Whether the words a proposal quotes are where they were, though the text around them has changed since:
/// accepting another proposal of the same section changes it, and so does the author's own hand. `section`
/// and `actual` say where the quote is now, and `target` where it was.
fn still_there(
    proposal: &CloseProposal,
    section: Option<&str>,
    actual: &Target,
    target: Option<&Target>,
) -> bool {
    let (Target::Root { ordinal: now, .. }, Some(Target::Root { ordinal: then, .. })) =
        (actual, target)
    else {
        return Some(actual) == target;
    };
    if Some(actual) == target {
        return true;
    }
    let same_section = now == then || (section.is_some() && section == proposal.section.as_deref());
    same_section && vivarium_core::tells_its_passage(&proposal.quote)
}

/// The text of a root the proposal makes. The file is made only if nobody made one of that name since: a
/// root is never replaced.
fn new_root_text(
    work: &Directory,
    proposal: &CloseProposal,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    if work.read(Path::new(&proposal.target)).is_ok() {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok((edited.unwrap_or(&proposal.replacement).to_owned(), None))
}

/// What the practice log would hold with this entry, and the hash of what it holds now.
fn accepted_practice(
    work: &Directory,
    proposal: &CloseProposal,
    edited: Option<&str>,
    day: &str,
) -> Result<(String, Option<String>), EngineError> {
    let space = voice::space_of(work)?;
    let current = match space.read(Path::new(&proposal.target)) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let source = match &current {
        Some(bytes) => String::from_utf8(bytes.clone()).map_err(io::Error::other)?,
        None => new_practice_log(proposal.section.as_deref().unwrap_or("Practice log")),
    };
    let entry = edited.unwrap_or(&proposal.replacement);
    Ok((
        add_practice_entry(&source, day, entry),
        current.as_deref().map(store::hash),
    ))
}

/// What the part would hold with this move written in its front matter, and the hash of what it holds
/// now. A move for the same character and the same arc replaces the earlier one.
fn accepted_function(
    work: &Directory,
    proposal: &CloseProposal,
    edited: Option<&str>,
) -> Result<(String, Option<String>), EngineError> {
    let bytes = work.read(Path::new(&proposal.target))?;
    let source = String::from_utf8(bytes).map_err(io::Error::other)?;
    let base = store::hash(source.as_bytes());
    let line = edited.unwrap_or(&proposal.replacement);
    let entry = Move::parse(line.trim()).ok_or_else(|| {
        EngineError::Invalid("a function reads «personaje > arco: lo que mueve»".to_owned())
    })?;
    let mut moves = read_moves(&source).unwrap_or_default();
    match moves.iter().position(|old| {
        same_name(&old.who, &entry.who)
            && old.arc.as_deref().map(vivarium_core::normalize_name)
                == entry.arc.as_deref().map(vivarium_core::normalize_name)
    }) {
        Some(at) => moves[at] = entry,
        None => moves.push(entry),
    }
    let text = with_moves(&source, &moves).ok_or_else(|| {
        EngineError::Invalid(
            "the part's front matter cannot hold what its characters move".to_owned(),
        )
    })?;
    Ok((text, Some(base)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Directory;
    use crate::store::decisions::CloseStatus;
    use crate::team::closing::record::section_target;
    use crate::team::payload::CloseKind;

    use crate::team::payload::CloseProposal;

    fn proposal(kind: CloseKind, target: &str) -> CloseProposal {
        CloseProposal {
            id: "p".to_owned(),
            target: target.to_owned(),
            title: None,
            root_type: None,
            section: None,
            quote: "Hola mundo.".to_owned(),
            replacement: "Hola faro.".to_owned(),
            edited: None,
            status: CloseStatus::Pending,
            voice: None,
            kind,
            note: None,
            found: None,
            by: None,
        }
    }

    /// The `verified:` stamp says the author confirmed a root; it is never written to a plan.
    #[test]
    fn accepting_a_plan_change_does_not_stamp_verified() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let source = "---\ntype: Episode\ntitle: Uno\n---\n\nHola mundo.\n";
        std::fs::write(folder.path().join("episode.md"), source)?;
        let work = Directory::open(folder.path())?;
        let body = super::split(source).body;
        let at = source
            .find("Hola mundo.")
            .map_or(0, |start| start - (source.len() - body.len()));
        let target = section_target(body, at).1;
        let (text, _) = accepted_write(
            (&work, ""),
            &proposal(CloseKind::Plan, "episode.md"),
            Some(&target),
            None,
            "2026-12-11T10:00:00Z",
        )?;
        assert_eq!(text, "---\ntype: Episode\ntitle: Uno\n---\n\nHola faro.\n");
        Ok(())
    }
}
