//! The review tray «Por revisar»: what the team proposes for the files that guide its later turns (its
//! identity, how she works with it, the notes of a work, a memory, a skill, a rule of her preferences). A
//! proposal never writes. It
//! waits here, in the layer it is about, until the author accepts it, edits it and accepts it, or rejects
//! it; only then does the store write. Each proposal is pinned to the exact entry it wanted to change: if
//! that entry is not what it was, the proposal is stale and is never applied.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::split;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::store::outcomes::{self, Decided, FOLDER, Outcome};
use crate::store::{self, Directory, Store, review};
use crate::team::memory::entries::AgentLayer;
use crate::team::memory::layers::Layers;
use crate::team::memory::settings::Caps;
use crate::team::memory::stage::{self, Refusal, Target};
use crate::team::memory::{apply, clean, rules};

const FILE: &str = "tray.json";

/// What a proposal is about.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TrayKind {
    /// A file of the layer: identity, author, work, or a memory.
    Memory,
    /// A skill's `SKILL.md`.
    Skill,
    /// A rule for her preferences, learned from her corrections: accepting it writes it to
    /// `voice/preferences.md` of her space.
    Preference,
}

/// The before and after a preference rule comes with, and the kind of scene it is for.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrayExample {
    /// What the team suggested and she did not want.
    pub before: String,
    /// What she kept or wanted instead.
    pub after: String,
    /// The kind of scene it is for; empty for every scene.
    pub scene: String,
}

/// What the proposal does to its entry.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TrayOperation {
    Add,
    Update,
    /// A memory stops holding: it moves under «Historial» and is never deleted.
    Invalidate,
}

/// A proposal as the layer keeps it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Stored {
    pub(crate) id: String,
    pub(crate) kind: TrayKind,
    /// `identity`, `author`, `work`, `memory/<slug>` or `skill/<name>`.
    pub(crate) target: String,
    pub(crate) operation: TrayOperation,
    /// What the entry is called: a memory's title, a skill's name.
    pub(crate) title: String,
    /// What it is about, for the record of what was decided: a memory's type, a document, `skill`.
    pub(crate) label: String,
    /// The proposed words; for an invalidation, the reason.
    pub(crate) text: String,
    /// Where the idea came from, as a reference to the conversation's turn.
    pub(crate) source: String,
    /// Who wrote it: `ai:claude`, `ai:codex` or `engine`.
    pub(crate) by: String,
    pub(crate) from_archive: bool,
    pub(crate) created: String,
    /// The part a memory holds from, with the hash its text had.
    #[serde(default)]
    pub(crate) valid_from: Option<String>,
    #[serde(default)]
    pub(crate) valid_from_hash: Option<String>,
    /// The root a memory is about.
    #[serde(default)]
    pub(crate) root: Option<String>,
    /// The hash of the entry's file when it was proposed; none when there was no file.
    pub(crate) base: Option<String>,
    /// Whether the author was told, at a natural close, that it waits.
    #[serde(default)]
    pub(crate) offered: bool,
    /// For a preference rule, its before and after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) example: Option<TrayExample>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct File {
    version: u8,
    items: Vec<Stored>,
}

/// A proposal as the tray shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrayItem {
    pub id: String,
    pub layer: AgentLayer,
    pub kind: TrayKind,
    pub target: String,
    pub operation: TrayOperation,
    pub title: String,
    pub text: String,
    /// What the entry says now, when there is one.
    pub current: Option<String>,
    pub source: String,
    /// The session that made it read files brought in from outside.
    pub from_archive: bool,
    /// The entry changed since the proposal was made: it is not applied.
    pub stale: bool,
    pub created: String,
    /// For a preference rule, its before and after, exactly as they would be written.
    pub example: Option<TrayExample>,
}

/// What the author is told once, at a natural close: that some proposals wait.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrayOffer {
    pub work_id: String,
    pub count: u32,
}

/// What the author decides about a proposal.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrayDecision {
    /// Accept it as it is or, with `edited`, with her own words.
    Accept {
        edited: Option<String>,
    },
    Reject,
}

fn path() -> PathBuf {
    PathBuf::from(FOLDER).join(FILE)
}

fn open(directory: &Directory) -> Result<(review::Sidecar, File), EngineError> {
    let sidecar = review::read_sidecar(directory, path())?;
    let file = sidecar.decode::<File>()?.unwrap_or_default();
    Ok((sidecar, file))
}

fn save(
    store: &mut Store,
    sidecar: &mut review::Sidecar,
    file: &mut File,
) -> Result<(), EngineError> {
    file.version = 1;
    sidecar.save(store, file).map_err(EngineError::from)
}

/// The proposals that wait in a layer, as they were kept.
pub(crate) fn waiting(layers: &Layers, layer: AgentLayer) -> Vec<Stored> {
    layers
        .record(layer, path())
        .and_then(|sidecar| sidecar.decode::<File>().ok().flatten())
        .map(|file| file.items)
        .unwrap_or_default()
}

/// The text of a proposal's entry now, and its hash.
fn held(layers: &Layers, layer: AgentLayer, item: &Stored) -> Option<String> {
    let target = Target::parse(&item.target)?;
    layers.read(layer, &target.file(layer)).ok().flatten()
}

fn hash_of(text: Option<&str>) -> Option<String> {
    text.map(|text| store::hash(text.as_bytes()))
}

fn shown(layers: &Layers, layer: AgentLayer, item: &Stored) -> TrayItem {
    let held = held(layers, layer, item);
    let stale = hash_of(held.as_deref()) != item.base;
    let current = held.map(|text| match item.kind {
        TrayKind::Memory if item.target.starts_with("memory/") => {
            split(&text).body.trim().to_owned()
        }
        _ => text,
    });
    TrayItem {
        id: item.id.clone(),
        layer,
        kind: item.kind,
        target: item.target.clone(),
        operation: item.operation,
        title: item.title.clone(),
        text: item.text.clone(),
        current,
        source: item.source.clone(),
        from_archive: item.from_archive,
        stale,
        created: item.created.clone(),
        example: item.example.clone(),
    }
}

/// Everything that waits, the work's first, with what each entry says now.
pub(crate) fn list(layers: &Layers) -> Vec<TrayItem> {
    [AgentLayer::Work, AgentLayer::Space]
        .into_iter()
        .flat_map(|layer| {
            waiting(layers, layer)
                .iter()
                .map(|item| shown(layers, layer, item))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Puts proposals in the layers they are about. One that is already waiting is not put twice.
pub(crate) fn keep(
    store: &mut Store,
    layers: &Layers,
    staged: Vec<(AgentLayer, Stored)>,
) -> Result<(), EngineError> {
    for layer in [AgentLayer::Work, AgentLayer::Space] {
        let Some(directory) = layers.directory(layer) else {
            continue;
        };
        let (mut sidecar, mut file) = open(directory)?;
        let before = file.items.len();
        for (_, item) in staged.iter().filter(|(of, _)| *of == layer) {
            if !file.items.iter().any(|held| stage::same(held, item)) {
                file.items.push(item.clone());
            }
        }
        if file.items.len() != before {
            save(store, &mut sidecar, &mut file)?;
        }
    }
    Ok(())
}

/// How many proposals the author has not yet been told wait, and from now on she has been.
pub(crate) fn offer(store: &mut Store, layers: &Layers) -> usize {
    let mut count = 0;
    for layer in [AgentLayer::Work, AgentLayer::Space] {
        let Some(directory) = layers.directory(layer) else {
            continue;
        };
        let Ok((mut sidecar, mut file)) = open(directory) else {
            continue;
        };
        let new: Vec<usize> = (0..file.items.len())
            .filter(|at| !file.items[*at].offered && !shown(layers, layer, &file.items[*at]).stale)
            .collect();
        for at in &new {
            file.items[*at].offered = true;
        }
        if !new.is_empty() && save(store, &mut sidecar, &mut file).is_ok() {
            count += new.len();
        }
    }
    count
}

fn locate(layers: &Layers, id: &str) -> Option<(AgentLayer, Stored)> {
    [AgentLayer::Work, AgentLayer::Space]
        .into_iter()
        .find_map(|layer| {
            waiting(layers, layer)
                .into_iter()
                .find(|item| item.id == id)
                .map(|item| (layer, item))
        })
}

/// What the store writes when the author accepts: her words if she changed them, else the proposal's.
fn accepted_text(
    item: &Stored,
    edited: Option<String>,
    caps: &Caps,
) -> Result<String, EngineError> {
    let text = edited.map_or_else(|| item.text.clone(), |edited| clean::plain(&edited));
    stage::fits(&item.target, item.operation, &text, caps).map_err(refused)?;
    Ok(text)
}

fn refused(refusal: Refusal) -> EngineError {
    EngineError::Invalid(refusal.to_string())
}

/// Applies the proposal the author accepted, with her words when she changed them: how it was decided.
fn accept(
    store: &mut Store,
    (layers, caps): (&Layers, &Caps),
    (directory, layer): (&Directory, AgentLayer),
    (item, edited): (&Stored, Option<String>),
    now: &str,
) -> Result<Decided, EngineError> {
    if shown(layers, layer, item).stale {
        return Err(EngineError::ExternalEditConflict);
    }
    let changed = edited.as_deref().is_some_and(|text| text != item.text);
    if item.kind == TrayKind::Preference {
        let rule = edited.map_or_else(|| item.text.clone(), |edited| clean::plain(&edited));
        rules::accept_rule(store, directory, item, rule.trim(), now)?;
        return Ok(if changed {
            Decided::Edited
        } else {
            Decided::Accepted
        });
    }
    let text = accepted_text(item, edited, caps)?;
    apply::apply(
        store,
        (directory, layer),
        item,
        &text,
        &now[..10.min(now.len())],
    )?;
    Ok(if changed {
        Decided::Edited
    } else {
        Decided::Accepted
    })
}

/// Applies or sets aside the proposal `id`. A stale proposal can only be set aside.
///
/// # Errors
/// If there is no such proposal, the entry changed since it was proposed, or the files cannot be written.
pub(crate) fn decide(
    store: &mut Store,
    layers: &Layers,
    caps: &Caps,
    (id, choice): (&str, TrayDecision),
    now: &str,
) -> Result<(), EngineError> {
    let (layer, item) = locate(layers, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let directory = layers
        .directory(layer)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let decided = match choice {
        TrayDecision::Reject => Decided::Rejected,
        TrayDecision::Accept { edited } => accept(
            store,
            (layers, caps),
            (directory, layer),
            (&item, edited),
            now,
        )?,
    };
    let (mut sidecar, mut file) = open(directory)?;
    file.items.retain(|held| held.id != id);
    save(store, &mut sidecar, &mut file)?;
    let outcome = Outcome {
        at: now,
        kind: match item.kind {
            TrayKind::Skill => "skill",
            TrayKind::Preference => "preference",
            TrayKind::Memory => "memory",
        },
        label: &item.label,
        outcome: decided,
        id: &item.id,
        part: None,
        quote: None,
        proposed: Some(outcomes::kept(&item.text)),
    };
    // The decision stands even when its record cannot be added: the record is a courtesy.
    outcomes::record_outcome(store, directory, &outcome).noted("agent", "outcome-not-recorded");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::read_mid_save;
    use crate::store::review::lock_at;

    /// An author space with one proposal waiting in it and one work.
    fn space_with_a_proposal() -> std::io::Result<tempfile::TempDir> {
        let space = tempfile::tempdir()?;
        std::fs::create_dir_all(space.path().join("tidewater"))?;
        std::fs::create_dir_all(space.path().join(FOLDER))?;
        let tray =
            br#"{"version":1,"items":[{"id":"one","kind":"preference","target":"preferences",
            "operation":"add","title":"Nora","label":"preference","text":"Nora","source":"test",
            "by":"engine","fromArchive":false,"created":"2026-12-31","base":null}]}"#;
        std::fs::write(space.path().join(path()), tray)?;
        Ok(space)
    }

    /// The author's decisions save the space's tray too with the open work's lock, so a reader takes that one as well.
    #[test]
    fn a_proposal_saved_while_the_tray_is_read_still_waits()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = space_with_a_proposal()?;
        let work = Directory::open(&space.path().join("tidewater"))?;
        let layers = Layers::open(&work)?;
        let kept = Directory::open(space.path())?;

        let reader = layers.clone();
        let read = read_mid_save(
            move || waiting(&reader, AgentLayer::Space).len(),
            || {
                let _files = lock_at(&work)?;
                let (mut sidecar, mut file) = open(&kept)?;
                file.items[0].offered = true;
                save(&mut Store::default(), &mut sidecar, &mut file)
            },
        )?;
        assert_eq!(read, 1);
        Ok(())
    }
}
