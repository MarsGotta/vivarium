//! `read_timeline` and the open threads of `read_story_state`: the story's events in story time and
//! what the story has opened and not closed, from the files alone.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::story::index::{Placement, ThreadState, Timeline, TimelineEvent, read_timeline};
use crate::team::tools::calls::can_read;
use crate::team::tools::story::{Ctx, clip};
use crate::tree;

const MAX_EVENTS: usize = 60;
const MAX_TOLD_IN: usize = 6;
const MAX_THREADS: usize = 40;
const WORDS_CHARS: usize = 160;
const MAX_SCENES: usize = 80;

fn timeline(ctx: &Ctx<'_>) -> Result<Timeline, String> {
    let mut found = read_timeline(&ctx.space, ctx.work.path(), &ctx.server.kit, None, None)
        .map_err(|error| error.to_string())?;
    found
        .events
        .retain(|event| !ctx.never.contains(&event.root.id));
    found
        .threads
        .retain(|thread| !ctx.never.contains(&thread.root.id));
    Ok(found)
}

/// What `read_timeline` answers: the events in story order, how each came to its place, the parts
/// that tell it (drafts marked), capped.
pub(crate) fn read(ctx: &Ctx<'_>) -> Result<Value, String> {
    let found = timeline(ctx)?;
    if !found.supported {
        return Ok(json!({ "supported": false, "events": [], "eventsTotal": 0 }));
    }
    let count = |placement: Placement| {
        found
            .events
            .iter()
            .filter(|event| event.placement == placement)
            .count()
    };
    let events = found
        .events
        .iter()
        .take(MAX_EVENTS)
        .map(|event| event_json(&found, event))
        .collect::<Vec<_>>();
    let with_data: Vec<Value> = found
        .scenes
        .iter()
        .filter(|scene| scene.when.is_some() || scene.place.is_some() || !scene.present.is_empty())
        .filter_map(|scene| {
            let part = found.parts.get(scene.part as usize)?;
            can_read(ctx.server, ctx.work, &part.id).then(|| {
                json!({
                    "branch": part.id, "label": part.label, "index": scene.index, "id": scene.id,
                    "when": scene.when.as_deref().map(|words| clip(words, WORDS_CHARS).0),
                    "timePlaced": scene.placed, "place": scene.place, "present": scene.present,
                    "kind": scene.kind, "inAWarning": scene.warned,
                })
            })
        })
        .collect();
    Ok(json!({
        "supported": true,
        "events": events,
        "scenes": with_data.iter().take(MAX_SCENES).collect::<Vec<_>>(),
        "scenesTotal": with_data.len(),
        "eventsTotal": found.events.len(),
        "truncated": found.events.len() > MAX_EVENTS,
        "summary": {
            "placedByWords": count(Placement::Words),
            "arranged": count(Placement::Arranged),
            "unplaced": count(Placement::Unplaced),
            "partsTold": found.parts.len(),
            "draftParts": found.parts.iter().filter(|part| part.draft).count(),
        },
    }))
}

fn event_json(found: &Timeline, event: &TimelineEvent) -> Value {
    let parts = event
        .told_in
        .iter()
        .filter_map(|at| found.parts.get(*at))
        .collect::<Vec<_>>();
    let told = parts
        .iter()
        .take(MAX_TOLD_IN)
        .map(|part| json!({ "branch": part.id, "label": part.label, "draft": part.draft }))
        .collect::<Vec<_>>();
    json!({
        "id": event.root.id, "name": event.root.name,
        "when": event.when.as_deref().map(|words| clip(words, WORDS_CHARS).0),
        "orderFrom": match event.placement {
            Placement::Words => "the author's words",
            Placement::Arranged => "the author's arrangement",
            Placement::Unplaced => "nothing yet",
        },
        "toldIn": told,
        "toldInTotal": parts.len(),
        "toldOnlyInDrafts": !parts.is_empty() && parts.iter().all(|part| part.draft),
    })
}

/// The threads the story has opened and not closed or given up, for `read_story_state`.
pub(crate) fn open_threads(ctx: &Ctx<'_>) -> Value {
    open_and_waiting(ctx).0
}

/// The open threads, and the ids of all that were planted and have not come back; none when the work's kit has no
/// threads to say it of.
pub(crate) fn open_and_waiting(ctx: &Ctx<'_>) -> (Value, Option<BTreeSet<String>>) {
    let Ok(found) = timeline(ctx) else {
        return (json!({ "open": [], "openTotal": 0 }), None);
    };
    let waiting = found
        .threads
        .iter()
        .filter(|thread| thread.waiting)
        .map(|thread| thread.root.id.clone())
        .collect();
    (open_json(ctx, &found), found.supported.then_some(waiting))
}

fn open_json(ctx: &Ctx<'_>, found: &Timeline) -> Value {
    let mut open = found
        .threads
        .iter()
        .filter(|thread| thread.state == ThreadState::Open)
        .collect::<Vec<_>>();
    // The ones the author wrote a question or an end for, before what only comes back now and then.
    open.sort_by_key(|thread| thread.opened.is_none() && thread.closes.is_none());
    let nodes = tree::scan_open(ctx.work, &ctx.server.kit);
    // «Parte (I)» is the name of many: the place says which.
    let place = |at: usize| {
        let id = &found.parts.get(at)?.id;
        let at = nodes.iter().position(|node| node.id == *id)?;
        Some(tree::short_label(&nodes, at))
    };
    let listed = open
        .iter()
        .take(MAX_THREADS)
        .map(|thread| {
            json!({
                "id": thread.root.id, "name": thread.root.name, "state": "open",
                "opened": thread.opened.as_deref().map(|words| clip(words, WORDS_CHARS).0),
                "plantedIn": thread.start.and_then(place).or_else(|| thread.planted_in.clone()),
                "plantedInDraft": thread.start
                    .and_then(|at| found.parts.get(at))
                    .is_some_and(|part| part.draft),
                "expectedClose": thread.closes.as_deref().map(|words| clip(words, WORDS_CHARS).0),
                "plantedNotReturned": thread.waiting,
            })
        })
        .collect::<Vec<_>>();
    json!({ "open": listed, "openTotal": open.len(), "truncated": open.len() > MAX_THREADS })
}
