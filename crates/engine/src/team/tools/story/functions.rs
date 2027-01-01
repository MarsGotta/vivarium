//! `read_character_functions`: what each character moves, part by part, the arcs the story announced
//! and the warnings that come from them, from the author's files alone. The close proposes a part's
//! function from it; nothing here writes.

use std::collections::BTreeSet;

use rmcp::model::Tool;
use serde_json::{Value, json};

use crate::story::functions::{self, CellState, FunctionWarning, StoryFunctions};
use crate::team::tools::calls::{can_read, empty_schema, read_tool, schema};
use crate::team::tools::story::{Ctx, FunctionArgs, READ_CHARACTER_FUNCTIONS, READ_SETUPS, clip};
use crate::tree::opened::OpenedWork;

const MAX_CHARACTERS: usize = 40;
const MAX_PARTS: usize = 80;
const MOVE_CHARS: usize = 200;

fn state(state: CellState) -> &'static str {
    match state {
        CellState::Absent => "absent",
        CellState::Unseen => "appears, not looked at",
        CellState::Quiet => "appears, moves nothing",
        CellState::Moved => "moves",
    }
}

/// The two reads of the story's function and its setups.
pub(crate) fn tools() -> Option<[Tool; 2]> {
    Some([
        read_tool(
            READ_CHARACTER_FUNCTIONS,
            "Use this when you need what each character has moved: part by part, what it moved and in which arc, or nothing, or not looked at yet, with the arcs the plan announced and the warnings for one that moves nothing or an arc that stalls. Takes an optional character root id.",
            schema::<FunctionArgs>()?,
        ),
        read_tool(
            READ_SETUPS,
            "Use this when the question is what the story planted or paid off: payoffs with no earlier planting and plantings never paid, each with the part, the scene and the sentence. Takes no arguments.",
            empty_schema(),
        ),
    ])
}

/// What the tool answers: the strip of every character, or of the one asked for by its root id.
pub(crate) fn read(ctx: &Ctx<'_>, character: Option<&str>) -> Result<Value, String> {
    let mut found = functions::read(&OpenedWork::with_kit(ctx.work.clone(), &ctx.server.kit));
    keep_back(&mut found, &ctx.never);
    if !found.supported {
        return Ok(json!({ "supported": false, "characters": [] }));
    }
    if let Some(asked) = character
        && !found.characters.iter().any(|known| known.id == asked)
    {
        return Err(format!(
            "there is no character called {asked} among those that appear in the parts; take its id from list_roots"
        ));
    }
    // The moves are the author's words about a part: only a part this run may read gives them.
    let readable: Vec<bool> = found
        .parts
        .iter()
        .map(|part| can_read(ctx.server, ctx.work, &part.id))
        .collect();
    let from = found.parts.len().saturating_sub(MAX_PARTS);
    Ok(json!({
        "supported": true,
        "note": "A part the author has not looked at is not evidence that nobody moves anything in it. Propose a function for the part that is closing: who appears in it, which arc each one moves and what, as in the lines recorded for the earlier parts.",
        "quietAfterParts": found.quiet_after,
        "stalledAfterParts": found.stalled_after,
        "parts": found.parts.iter().skip(from).map(|part| json!({
            "branch": part.id, "label": part.label, "draft": part.draft, "recorded": part.recorded,
        })).collect::<Vec<_>>(),
        "characters": characters(&found, character, from, &readable),
        "charactersTotal": found.characters.len(),
        "arcs": arcs(&found),
        "warnings": found.warnings.iter().map(warning).collect::<Vec<_>>(),
        "unresolvedLines": found.unknown.iter()
            .filter(|line| found.parts.iter().zip(&readable).any(|(part, may)| *may && (part.id == line.part || part.label == line.part)))
            .map(|line| json!({ "part": line.part, "line": line.line })).collect::<Vec<_>>(),
    }))
}

/// Leaves out what is about a root the author keeps from the team, before anything is counted.
fn keep_back(found: &mut StoryFunctions, never: &BTreeSet<String>) {
    let goes = |id: &str| !never.contains(id);
    found.characters.retain(|row| goes(&row.id));
    found.arcs.retain(|arc| goes(&arc.id));
    found.warnings.retain(|warning| match warning {
        FunctionWarning::QuietCharacter { root_id, .. }
        | FunctionWarning::StalledArc { root_id, .. } => goes(root_id),
    });
}

fn characters(
    found: &StoryFunctions,
    only: Option<&str>,
    from: usize,
    readable: &[bool],
) -> Vec<Value> {
    found
        .characters
        .iter()
        .filter(|row| only.is_none_or(|asked| row.id == asked))
        .take(MAX_CHARACTERS)
        .map(|row| {
            let parts = row.cells[from..]
                .iter()
                .zip(&found.parts[from..])
                .zip(&readable[from..])
                .map(|((cell, part), may)| {
                    json!({
                        "branch": part.id, "part": part.label, "state": state(cell.state),
                        "moves": cell.moves.iter().filter(|_| *may).map(|view| json!({
                            "arc": view.arc, "arcId": view.arc_id,
                            "what": clip(&view.text, MOVE_CHARS).0,
                        })).collect::<Vec<_>>(),
                    })
                })
                .collect::<Vec<_>>();
            json!({ "id": row.id, "name": row.name, "parts": parts })
        })
        .collect()
}

fn arcs(found: &StoryFunctions) -> Vec<Value> {
    found
        .arcs
        .iter()
        .map(|arc| {
            json!({
                "id": arc.id, "name": arc.name, "announced": arc.announced, "finished": arc.finished,
                "advancedIn": arc.advanced_in.iter().filter_map(|at| found.parts.get(*at))
                    .map(|part| json!({ "branch": part.id, "part": part.label })).collect::<Vec<_>>(),
            })
        })
        .collect()
}

fn warning(found: &FunctionWarning) -> Value {
    match found {
        FunctionWarning::QuietCharacter {
            root_id,
            name,
            first,
            last,
            parts,
            ..
        } => json!({
            "kind": "quietCharacter", "id": root_id, "name": name, "from": first, "to": last, "parts": parts,
        }),
        FunctionWarning::StalledArc {
            root_id,
            name,
            since,
            parts,
            place,
            ..
        } => json!({
            "kind": "stalledArc", "id": root_id, "name": name, "lastAdvancedIn": since, "parts": parts,
            "announcedIn": place,
        }),
    }
}
