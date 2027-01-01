//! Scenes as the engine offers them: the list of a work's parts with the scenes of each, the changes
//! the author makes (give scenes an id, start a scene, join two, say what a scene is), and the reads
//! the AI assistants have. The text stays in the part's file: a scene is the stretch between two scene
//! breaks, kept by a marker comment that carries its id and what the author said about it (see
//! `vivarium_core::scenes`). Nothing here is cached: the scenes of a part are read from its file.
//!
//! The builders that come next (the timeline by scene, the knowledge ledger, the character function)
//! start from [`read_parts`], which gives every scene with its identity, its data and its text, and
//! from [`SceneAction::Set`], the one way the author's data about a scene is written.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Document, Kit, Scene, SceneError, SceneMeta};

use crate::base::error::EngineError;
use crate::base::random;
use crate::kit::{SceneKind, scenes as kit_scenes};
use crate::store::Directory;
use crate::tree::Node;
use crate::tree::opened::OpenedWork;

/// The most characters of any one piece of what the author says about a scene.
const FIELD_LIMIT: usize = 200;
/// The most names one scene lists as present.
const PRESENT_LIMIT: usize = 40;
/// How much of a scene's first words the lists show.
const EXCERPT: usize = 90;

/// A line of a scene's data that this version does not know, kept as it was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneField {
    /// The key.
    pub key: String,
    /// The value.
    pub value: String,
}

/// One scene of a part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneInfo {
    /// Its place in the part, from 0.
    pub index: u32,
    /// Its identity, written in the file; none until something refers to the scene.
    pub id: Option<String>,
    /// The identifier of the block that is the break opening it, in the editor; none for the first.
    pub break_block: Option<String>,
    /// The identifier of the block that is its marker when the marker has a block of its own (the
    /// first scene's), in the editor.
    pub marker_block: Option<String>,
    /// The identifier of its first block of prose, in the editor.
    pub first_block: Option<String>,
    /// The identifier of its last block of prose, in the editor.
    pub last_block: Option<String>,
    /// When it happens in the story, in the author's words.
    pub when: Option<String>,
    /// Where it happens.
    pub place: Option<String>,
    /// Who is present.
    pub present: Vec<String>,
    /// What kind of scene it is: an id of the kit's kinds, or the author's word.
    pub kind: Option<String>,
    /// What else the marker says.
    pub extra: Vec<SceneField>,
    /// Its first words.
    pub excerpt: String,
}

/// The scenes of one part of the work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartScenes {
    /// The part's branch identifier.
    pub branch_id: String,
    /// The scenes, in order.
    pub scenes: Vec<SceneInfo>,
}

/// The scenes of every part of a work, and what the kit says about scenes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneList {
    /// The kinds of scene the kit offers.
    pub kinds: Vec<SceneKind>,
    /// The parts, in tree order.
    pub parts: Vec<PartScenes>,
}

/// What the author says about a scene, from its popover.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneData {
    /// When it happens in the story.
    pub when: Option<String>,
    /// Where it happens.
    pub place: Option<String>,
    /// Who is present.
    pub present: Vec<String>,
    /// What kind of scene it is.
    pub kind: Option<String>,
}

/// What the author does to the scenes of the open part.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SceneAction {
    /// Give every scene that has none an id, so that comments and checks can name it. One whose marker would
    /// stand inside a comment of the author's gets none.
    Ensure,
    /// Start a new scene after a block: the text that follows it becomes the new scene.
    SplitAfter {
        /// The block of the editor the new scene starts after.
        block: String,
    },
    /// Join a scene to the one before it.
    Join {
        /// The scene's place in the part, from 0.
        scene: u32,
    },
    /// Say what a scene is.
    Set {
        /// The scene's place in the part, from 0.
        scene: u32,
        /// What the author says.
        data: SceneData,
    },
}

/// What a change to the scenes of the open part returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// The id of the scene the change started, when it started one.
    pub started: Option<String>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 8] {
    [
        SceneField::decl(config),
        SceneInfo::decl(config),
        SceneKind::decl(config),
        PartScenes::decl(config),
        SceneList::decl(config),
        SceneData::decl(config),
        SceneAction::decl(config),
        SceneReceipt::decl(config),
    ]
}

/// One scene with its text, as the readers that come after this piece need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SceneRecord {
    pub(crate) info: SceneInfo,
    /// Its prose, without its break and its marker.
    pub(crate) text: String,
}

/// A part of the work with its scenes read from its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PartRecord {
    pub(crate) branch_id: String,
    pub(crate) label: String,
    /// Whether the part is not published.
    pub(crate) draft: bool,
    pub(crate) scenes: Vec<SceneRecord>,
}

pub(crate) fn info(document: &Document, scene: &Scene) -> SceneInfo {
    let text = document.scene_text(scene);
    SceneInfo {
        index: u32::try_from(scene.index).unwrap_or(u32::MAX),
        id: scene.id.clone(),
        break_block: scene.break_block.clone(),
        marker_block: scene.marker_block.clone(),
        first_block: scene.first_block.clone(),
        last_block: scene.last_block.clone(),
        when: scene.meta.when.clone(),
        place: scene.meta.place.clone(),
        present: scene.meta.present.clone(),
        kind: scene.meta.kind.clone(),
        extra: scene
            .meta
            .extra
            .iter()
            .map(|(key, value)| SceneField {
                key: key.clone(),
                value: value.clone(),
            })
            .collect(),
        excerpt: text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(EXCERPT)
            .collect(),
    }
}

/// The scenes of an open document, in order.
pub(crate) fn infos(document: &Document) -> Vec<SceneInfo> {
    document
        .scenes()
        .iter()
        .map(|scene| info(document, scene))
        .collect()
}

/// Every part of the work (a branch with nothing inside it) with its scenes, in tree order.
pub(crate) fn read_parts(work: &OpenedWork<'_>) -> Vec<PartRecord> {
    let nodes = work.nodes();
    nodes
        .iter()
        .enumerate()
        .filter(|(at, _)| !nodes.iter().any(|other| other.parent == Some(*at)))
        .filter_map(|(_, node)| Some(record(node, work.text(&node.id)?)))
        .collect()
}

/// The scenes of one part alone: none when `branch` is no part of the work.
pub(crate) fn read_part(work: &OpenedWork<'_>, branch: &str) -> Option<PartRecord> {
    let nodes = work.nodes();
    let at = nodes.iter().position(|node| node.id == branch)?;
    if nodes.iter().any(|other| other.parent == Some(at)) {
        return None;
    }
    Some(record(&nodes[at], work.text(branch)?))
}

fn record(node: &Node, source: &str) -> PartRecord {
    let document = node.document(source.to_owned());
    let scenes = document
        .scenes()
        .iter()
        .map(|scene| SceneRecord {
            info: info(&document, scene),
            text: document.scene_text(scene).to_owned(),
        })
        .collect();
    PartRecord {
        branch_id: node.id.clone(),
        label: node.label.clone(),
        draft: !node.firm,
        scenes,
    }
}

/// What the work's navigator lists.
pub(crate) fn list(work: &Directory, kit: &Kit) -> SceneList {
    SceneList {
        kinds: kit_scenes(kit).kinds,
        parts: read_parts(&OpenedWork::with_kit(work.clone(), kit))
            .into_iter()
            .map(|part| PartScenes {
                branch_id: part.branch_id,
                scenes: part.scenes.into_iter().map(|scene| scene.info).collect(),
            })
            .collect(),
    }
}

/// A scene of the work by its id, with the part that holds it.
pub(crate) fn find_by_id<'a>(
    parts: &'a [PartRecord],
    id: &str,
) -> Option<(&'a PartRecord, &'a SceneRecord)> {
    parts.iter().find_map(|part| {
        part.scenes
            .iter()
            .find(|scene| scene.info.id.as_deref() == Some(id))
            .map(|scene| (part, scene))
    })
}

/// A short identifier no other scene of the part has.
fn mint() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static FALLBACK: AtomicU64 = AtomicU64::new(0);
    // A counter keeps the fallback new each time, so the callers that loop until an id is new end.
    random::short().unwrap_or_else(|_| {
        format!(
            "s{:x}{:x}",
            std::process::id(),
            FALLBACK.fetch_add(1, Ordering::Relaxed)
        )
    })
}

fn invalid(error: &SceneError) -> EngineError {
    EngineError::Invalid(error.to_string())
}

fn limited(value: Option<String>) -> Result<Option<String>, EngineError> {
    let value = value.map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "));
    match value {
        Some(text) if text.chars().count() > FIELD_LIMIT => Err(EngineError::Invalid(
            "a scene's data is too long".to_owned(),
        )),
        other => Ok(other.filter(|text| !text.is_empty())),
    }
}

/// The new text of a part after an action, and the id of the scene it started.
pub(crate) fn change(
    document: &Document,
    kit: &Kit,
    action: SceneAction,
) -> Result<(String, Option<String>), EngineError> {
    let with_ids = |doc: &Document| doc.with_scene_ids(&mut mint);
    match action {
        SceneAction::Ensure => Ok((
            with_ids(document).unwrap_or_else(|| document.source().to_owned()),
            None,
        )),
        SceneAction::SplitAfter { block } => {
            let rule = kit_scenes(kit).break_line;
            let (text, id) = document
                .split_scene_after(&block, &rule, &mut mint)
                .map_err(|error| invalid(&error))?;
            Ok((text, Some(id)))
        }
        SceneAction::Join { scene } => document
            .join_scene(scene as usize)
            .map(|text| (text, None))
            .map_err(|error| invalid(&error)),
        SceneAction::Set { scene, data } => set(document, scene as usize, data),
    }
}

/// The new text of a part after the author says what scene `index` is: every scene that can have a marker
/// gets an id first, since the data lives there.
fn set(
    document: &Document,
    index: usize,
    data: SceneData,
) -> Result<(String, Option<String>), EngineError> {
    if index >= document.scenes().len() {
        return Err(EngineError::Invalid("there is no such scene".to_owned()));
    }
    if data.present.len() > PRESENT_LIMIT {
        return Err(EngineError::Invalid("too many names".to_owned()));
    }
    let marked = document
        .with_scene_ids(&mut mint)
        .map_or_else(|| document.clone(), Document::parse);
    let meta = SceneMeta {
        when: limited(data.when)?,
        place: limited(data.place)?,
        present: data
            .present
            .into_iter()
            .filter_map(|name| limited(Some(name)).transpose())
            .collect::<Result<_, _>>()?,
        kind: limited(data.kind)?,
        extra: marked.scenes()[index].meta.extra.clone(),
    };
    marked
        .with_scene_meta(index, &meta)
        .map(|text| (text, None))
        .map_err(|error| invalid(&error))
}

/// The new text of a part after the author accepts that the AI is right about who is present in scene
/// `index`: the name goes in the marker beside what the author listed, never in her list. Every scene
/// that can have a marker gets an id first, since the data lives there.
pub(crate) fn accept_present(
    document: &Document,
    index: usize,
    name: &str,
) -> Result<String, EngineError> {
    if index >= document.scenes().len() {
        return Err(EngineError::Invalid("there is no such scene".to_owned()));
    }
    let marked = document
        .with_scene_ids(&mut mint)
        .map_or_else(|| document.clone(), Document::parse);
    let meta = marked.scenes()[index].meta.with_ai_present(name);
    marked
        .with_scene_meta(index, &meta)
        .map_err(|error| invalid(&error))
}

/// The new text of a part after the author says, for scene `index`, that a character is there, is not
/// there, or that the names should decide again. It goes in the marker beside what the author listed
/// and what she accepted from the AI, never in her list.
pub(crate) fn set_said(
    document: &Document,
    index: usize,
    name: &str,
    said: Option<vivarium_core::Said>,
) -> Result<String, EngineError> {
    if index >= document.scenes().len() {
        return Err(EngineError::Invalid("there is no such scene".to_owned()));
    }
    let marked = document
        .with_scene_ids(&mut mint)
        .map_or_else(|| document.clone(), Document::parse);
    let meta = marked.scenes()[index].meta.with_said(name, said);
    marked
        .with_scene_meta(index, &meta)
        .map_err(|error| invalid(&error))
}
