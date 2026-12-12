//! `search_canon` and `read_canon`: the work's canon documents, read by who said what to whom and where.
//! The AI checks canon with these before it asserts anything about it; nothing here writes.

use serde_json::{Value, json};

use super::{Ctx, SearchCanonArgs, clip};
use crate::canon::{self, CanonHit, CanonSearchQuery};

/// The most lines a search or a read answers with, so one call never swamps the run.
const MOST_LINES: usize = 40;
const MOST_READ: usize = 120;
const TEXT_CHARS: usize = 400;

pub(super) fn hit_json(hit: &CanonHit) -> Value {
    json!({
        "document": hit.document,
        "line": hit.line.id,
        "speaker": hit.line.speaker,
        "addressee": hit.line.addressee,
        "text": clip(&hit.line.text, TEXT_CHARS).0,
        "episode": hit.episode,
        "scene": hit.scene,
    })
}

/// What `search_canon` answers: the lines that match, each with its anchor and where it is.
pub(super) fn search(ctx: &Ctx<'_>, asked: SearchCanonArgs) -> Result<Value, String> {
    let documents = canon::documents(ctx.work);
    if documents.is_empty() {
        return Ok(
            json!({ "documents": 0, "total": 0, "hits": [], "note": "the work has no canon documents" }),
        );
    }
    let query = CanonSearchQuery {
        speaker: asked.speaker.unwrap_or_default(),
        addressee: asked.addressee.unwrap_or_default(),
        words: asked.words.unwrap_or_default(),
        scene: asked.scene.unwrap_or_default(),
        document: asked.document,
    };
    if query.speaker.trim().is_empty()
        && query.addressee.trim().is_empty()
        && query.words.trim().is_empty()
        && query.scene.trim().is_empty()
    {
        return Err("search_canon needs a speaker, an addressee, words or a scene".to_owned());
    }
    let found = canon::search(ctx.work, &query, MOST_LINES).map_err(|error| error.to_string())?;
    Ok(json!({
        "documents": documents.len(),
        "total": found.total,
        "truncated": usize::try_from(found.total).unwrap_or(usize::MAX) > found.hits.len(),
        "hits": found.hits.iter().map(hit_json).collect::<Vec<_>>(),
    }))
}

/// What `read_canon` answers: the documents, or one document's scenes and a run of its lines.
pub(super) fn read(
    ctx: &Ctx<'_>,
    document: Option<String>,
    scene: Option<String>,
    from: Option<String>,
) -> Result<Value, String> {
    let Some(id) = document else {
        let listed = canon::documents(ctx.work);
        return Ok(json!({
            "documents": listed.iter().map(|found| json!({
                "document": found.id, "title": found.title, "source": found.source,
                "lines": found.lines, "attributed": found.attributed, "scenes": found.scenes,
            })).collect::<Vec<_>>(),
        }));
    };
    let view = canon::view(ctx.work, &id).map_err(|error| error.to_string())?;
    let wanted = scene.as_deref().map(vivarium_core::fold_name);
    let starts = from.as_deref();
    let mut lines = Vec::new();
    let mut total = 0;
    let mut started = starts.is_none();
    for line in &view.lines {
        started = started || starts == Some(line.id.as_str());
        let place = line.scene.and_then(|at| view.scenes.get(at as usize));
        let episode = place
            .and_then(|found| found.episode)
            .and_then(|at| view.scenes.get(at as usize));
        let inside = wanted.as_deref().is_none_or(|name| {
            [place, episode].into_iter().flatten().any(|found| {
                found.id == scene.as_deref().unwrap_or_default()
                    || vivarium_core::fold_name(&found.title).contains(name.trim())
            })
        });
        if started && inside {
            total += 1;
            if lines.len() < MOST_READ {
                lines.push(json!({
                    "line": line.id, "speaker": line.speaker, "addressee": line.addressee,
                    "text": clip(&line.text, TEXT_CHARS).0,
                    "scene": place.map(|found| found.title.clone()),
                }));
            }
        }
    }
    Ok(json!({
        "document": id, "title": view.document.title,
        "scenes": view.scenes.iter().map(|found| json!({ "id": found.id, "title": found.title, "level": found.level })).collect::<Vec<_>>(),
        "total": total, "truncated": total > lines.len(), "lines": lines,
    }))
}
