//! `list_scenes` and `read_scene`: the scenes inside the parts, read from the author's files. A scene is
//! the stretch between two scene breaks; the author's data about it (when, where, who is there, what
//! kind it is) sits in its marker. Nothing here writes: a scene that has no id yet is named by its part
//! and its place in it.

use serde_json::{Value, json};

use crate::kit;
use crate::team::tools::calls::can_read;
use crate::team::tools::story::{Ctx, clip};
use crate::text::scenes::{PartRecord, SceneRecord, find_by_id, read_parts};
use crate::tree::opened::OpenedWork;

const MAX_PARTS: usize = 60;
const MAX_SCENES: usize = 60;
const EXCERPT_CHARS: usize = 120;
const TEXT_CHARS: usize = 24_000;

/// The parts this run may read: the same ones `read_branch` opens, and no others.
fn readable(ctx: &Ctx<'_>) -> Vec<PartRecord> {
    read_parts(&OpenedWork::with_kit(ctx.work.clone(), &ctx.server.kit))
        .into_iter()
        .filter(|part| can_read(ctx.server, ctx.work, &part.branch_id))
        .collect()
}

fn data(scene: &SceneRecord) -> Value {
    let info = &scene.info;
    json!({
        "index": info.index,
        "id": info.id,
        "when": info.when,
        "place": info.place,
        "present": info.present,
        "kind": info.kind,
        "extra": info.extra.iter().map(|f| json!({ "key": f.key, "value": f.value })).collect::<Vec<_>>(),
    })
}

fn part_json(part: &PartRecord) -> Value {
    let scenes = part
        .scenes
        .iter()
        .take(MAX_SCENES)
        .map(|scene| {
            let mut value = data(scene);
            value["excerpt"] = json!(clip(&scene.info.excerpt, EXCERPT_CHARS).0);
            value
        })
        .collect::<Vec<_>>();
    json!({
        "branch": part.branch_id,
        "label": part.label,
        "draft": part.draft,
        "scenes": scenes,
        "scenesTotal": part.scenes.len(),
        "truncated": part.scenes.len() > MAX_SCENES,
    })
}

/// What `list_scenes` answers: the parts with their scenes, each with its id (when it has one), its
/// data and its first words.
pub(crate) fn list(ctx: &Ctx<'_>, branch: Option<&str>) -> Result<Value, String> {
    let parts = readable(ctx);
    let chosen: Vec<&PartRecord> = match branch {
        Some(id) => vec![
            parts
                .iter()
                .find(|part| part.branch_id == id)
                .ok_or_else(|| format!("there is no part called {id} in this work"))?,
        ],
        None => parts.iter().collect(),
    };
    Ok(json!({
        "parts": chosen.iter().take(MAX_PARTS).map(|part| part_json(part)).collect::<Vec<_>>(),
        "partsTotal": chosen.len(),
        "truncated": chosen.len() > MAX_PARTS,
        "kinds": kit::scenes(&ctx.server.kit).kinds.iter().map(|k| json!({ "id": k.id, "label": k.label })).collect::<Vec<_>>(),
    }))
}

/// What `read_scene` answers: one scene's prose and data, found by id or by part and place.
pub(crate) fn read(
    ctx: &Ctx<'_>,
    scene: Option<&str>,
    branch: Option<&str>,
    index: Option<u32>,
) -> Result<Value, String> {
    let parts = readable(ctx);
    let (part, found) = match (scene, branch, index) {
        (Some(id), None, None) => {
            find_by_id(&parts, id).ok_or_else(|| format!("there is no scene with the id {id}"))?
        }
        (None, Some(branch), Some(index)) => {
            let part = parts
                .iter()
                .find(|part| part.branch_id == branch)
                .ok_or_else(|| format!("there is no part called {branch} in this work"))?;
            let found = part
                .scenes
                .iter()
                .find(|scene| scene.info.index == index)
                .ok_or_else(|| format!("{branch} has no scene {index}"))?;
            (part, found)
        }
        _ => return Err("read_scene takes a scene id, or a branch and a scene index".to_owned()),
    };
    let at = found.info.index as usize;
    let (text, truncated) = clip(&found.text, TEXT_CHARS);
    let beside = |scene: Option<&SceneRecord>| {
        scene.map(|s| json!({ "index": s.info.index, "id": s.info.id }))
    };
    Ok(json!({
        "branch": part.branch_id,
        "label": part.label,
        "draft": part.draft,
        "scene": data(found),
        "text": text,
        "truncated": truncated,
        "previous": beside(at.checked_sub(1).and_then(|i| part.scenes.get(i))),
        "next": beside(part.scenes.get(at + 1)),
        "scenesInPart": part.scenes.len(),
    }))
}
