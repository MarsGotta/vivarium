//! What the chat may propose for the files that guide its later turns, and the one read of the author's
//! notes that «Preparar el equipo» needs. A proposal here never writes: it is checked, held with the
//! turn and put in the review tray «Por revisar» when the reply is kept, and only the author's accept
//! writes it.

use std::path::Path;

use rmcp::model::{CallToolResult, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::Deserialize;

use super::Vivarium;
use super::chat::Scope;
use super::tools::{answer, empty_schema, parse, read_tool, refused, schema};
use crate::agent::{
    self, AgentLayer, Context, Layers, New, Provenance, Refusal, Target, TrayOperation,
};
use crate::store::{self, Directory};

pub(super) const PROPOSE_MEMORY: &str = "propose_memory";
pub(super) const PROPOSE_SKILL: &str = "propose_skill";
pub(super) const READ_AUTHOR_NOTES: &str = "read_author_notes";

/// The most of one note that is read, in characters.
const NOTE_LIMIT: usize = 20_000;
/// The most files of a folder of notes that are read.
const NOTE_FILES: usize = 12;

#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Layer {
    Space,
    Work,
}

#[derive(Deserialize, JsonSchema, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Operation {
    Add,
    Update,
    Invalidate,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProposeMemory {
    /// `space` for what holds in every work of the author, `work` for this work alone. identity and
    /// author are always `space`, and work is always `work`.
    layer: Layer,
    /// `identity` (who the team is), `author` (how she works with it), `work` (what the team should know
    /// in this work) or `memory/<name>` for one memory: an agreement of work, a preference that is not
    /// about voice, an open question, a path tried and dropped, or a reference. A name is lower-case
    /// letters, digits and hyphens.
    target: String,
    /// `add` a new entry, `update` an existing one with new words, or `invalidate` a memory that no
    /// longer holds (it moves to the history and is never deleted).
    operation: Operation,
    /// The words of the entry, whole, in the author's language: for add and update the new text, for
    /// invalidate the reason. Only the words; Vivarium writes the file's header.
    text: String,
    /// A memory's title in the index, in one line. Needed to add a memory.
    title: Option<String>,
    /// A memory's type: agreement, preference, open-question, rejected or reference. Needed to add one.
    kind: Option<String>,
    /// The part (a branch id) the memory holds from, when it is only true from there on.
    valid_from: Option<String>,
    /// The root (its id) the memory is about, when it is about one.
    root: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProposeSkill {
    /// `space` for a skill of the author, `work` for one only of this work.
    layer: Layer,
    /// The skill's name: lower-case letters, digits and hyphens.
    name: String,
    /// The whole new SKILL.md, with its header (name and description) and its body. When the skill
    /// exists, the version it has is kept in its `.archive` folder.
    text: String,
}

fn proposal(
    name: &'static str,
    description: &'static str,
    input: std::sync::Arc<JsonObject>,
) -> Tool {
    Tool::new(name, description, input)
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false))
}

pub(super) fn definitions() -> Option<[Tool; 2]> {
    Some([
        proposal(
            PROPOSE_MEMORY,
            "Proposes a change to a file that guides the team's later turns: its identity, how the author works with it, the notes of this work or one memory. It writes nothing: the proposal waits in the author's «Por revisar» tray until she accepts, edits or rejects it, and she is not interrupted. Use it only for what has no other home (a fact of the story goes to a root with propose_document, a rule of voice to the voice). Check read_memory and search_memory first, and never propose what the files already say.",
            schema::<ProposeMemory>()?,
        ),
        proposal(
            PROPOSE_SKILL,
            "Proposes a new skill or a corrected SKILL.md of one of the author's skills. It writes nothing: the proposal waits in the author's «Por revisar» tray, and if she accepts, the version the skill had is archived beside it, never deleted.",
            schema::<ProposeSkill>()?,
        ),
    ])
}

/// What a chat is offered besides its reads: the two proposals and, to «Preparar el equipo», the notes.
pub(super) fn offered(prepare: bool) -> Option<Vec<Tool>> {
    let mut tools = Vec::from(definitions()?);
    if prepare {
        tools.push(notes_tool());
    }
    Some(tools)
}

/// The read of the author's own notes, offered only to «Preparar el equipo».
fn notes_tool() -> Tool {
    read_tool(
        READ_AUTHOR_NOTES,
        "Reads the notes the author keeps about how she works: her AGENTS.md at the root of her space, when there is one, and the files of her voice/ and practice/ folders. Takes no arguments.",
        empty_schema(),
    )
}

pub(super) fn handles(name: &str) -> bool {
    matches!(name, PROPOSE_MEMORY | PROPOSE_SKILL | READ_AUTHOR_NOTES)
}

pub(super) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let (Some(work), Some(scope)) = (server.work_dir(), server.chat()) else {
        return refused("no conversation is open");
    };
    match name {
        PROPOSE_MEMORY => propose_memory(server, work, &scope, arguments),
        PROPOSE_SKILL => propose_skill(server, work, &scope, arguments),
        _ if scope.prepare && arguments.is_empty() => notes(server, work),
        _ => refused("that tool is not available now"),
    }
}

fn layer_of(layer: Layer) -> AgentLayer {
    match layer {
        Layer::Space => AgentLayer::Space,
        Layer::Work => AgentLayer::Work,
    }
}

fn propose_memory(
    server: &Vivarium,
    work: &Directory,
    scope: &Scope,
    arguments: JsonObject,
) -> CallToolResult {
    let Ok(asked) = parse::<ProposeMemory>(arguments) else {
        return refused("propose_memory takes a layer, a target, an operation and the words");
    };
    let target = match Target::parse(&asked.target) {
        Some(target @ (Target::Identity | Target::Author | Target::Work | Target::Memory(_))) => {
            target
        }
        _ => return refused(Refusal::Target.to_string()),
    };
    let Ok(valid_from) = held_place(server, work, asked.valid_from.as_deref()) else {
        return refused(agent::elsewhere().to_string());
    };
    if asked
        .root
        .as_deref()
        .is_some_and(|root| !is_root(work, root))
    {
        return refused(agent::elsewhere().to_string());
    }
    let operation = match asked.operation {
        Operation::Add => TrayOperation::Add,
        Operation::Update => TrayOperation::Update,
        Operation::Invalidate => TrayOperation::Invalidate,
    };
    hold(
        server,
        work,
        scope,
        New {
            layer: layer_of(asked.layer),
            target,
            operation,
            text: asked.text,
            title: asked.title,
            kind: asked.kind,
            valid_from,
            root: asked.root,
        },
    )
}

fn propose_skill(
    server: &Vivarium,
    work: &Directory,
    scope: &Scope,
    arguments: JsonObject,
) -> CallToolResult {
    let Ok(asked) = parse::<ProposeSkill>(arguments) else {
        return refused("propose_skill takes a layer, a skill name and the whole SKILL.md");
    };
    let Some(target @ Target::Skill(_)) = Target::parse(&format!("skill/{}", asked.name)) else {
        return refused(Refusal::Target.to_string());
    };
    hold(
        server,
        work,
        scope,
        New {
            layer: layer_of(asked.layer),
            target,
            operation: TrayOperation::Update,
            text: asked.text,
            title: None,
            kind: None,
            valid_from: None,
            root: None,
        },
    )
}

/// The part a memory holds from, as a path and the hash its text has now, when the work has that part.
fn held_place(
    server: &Vivarium,
    work: &Directory,
    id: Option<&str>,
) -> Result<Option<(String, String)>, ()> {
    let Some(id) = id else { return Ok(None) };
    server.branch_file(work, id).ok_or(())?;
    let bytes = work.read(Path::new(id)).map_err(|_| ())?;
    Ok(Some((id.to_owned(), store::hash(&bytes))))
}

fn is_root(work: &Directory, id: &str) -> bool {
    crate::roots::root_sources(work)
        .iter()
        .any(|root| root.id == id)
}

/// Checks the proposal and holds it with the turn: the tray gets it when the reply is kept.
fn hold(server: &Vivarium, work: &Directory, scope: &Scope, new: New) -> CallToolResult {
    let (Ok(layers), Ok(id)) = (Layers::open(work), crate::random::uuid()) else {
        return refused("the author's layers cannot be opened");
    };
    let layer = new.layer;
    let caps = agent::caps_of(&layers);
    let mut waiting = agent::tray_waiting(&layers, layer);
    waiting.extend(scope.staged_tray());
    let origin = Provenance {
        id,
        source: format!(
            "{}/{}/{}.json#{}",
            server.work,
            super::chat::FOLDER,
            scope.conversation(),
            scope.turn_id()
        ),
        from_archive: false,
        by: scope.by().to_owned(),
        at: (server.now)(),
    };
    let context = Context {
        layers: &layers,
        caps: &caps,
        waiting: &waiting,
    };
    match agent::stage(&context, new, origin) {
        Ok(item) => {
            let id = item.id.clone();
            scope.stage_tray(layer, item);
            answer(
                serde_json::json!({
                    "status": "waiting",
                    "id": id,
                    "note": "It waits in the author's tray; she decides, and she is not interrupted."
                })
                .to_string(),
            )
        }
        Err(refusal) if refusal.dropped() => answer(
            serde_json::json!({ "status": "dropped", "why": refusal.to_string() }).to_string(),
        ),
        Err(refusal) => refused(refusal.to_string()),
    }
}

/// One note, whole up to its limit, with the words «cut» when it was longer.
fn note(space: &Directory, relative: &Path) -> Option<serde_json::Value> {
    let bytes = space.read(relative).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let cut = text.chars().count() > NOTE_LIMIT;
    Some(serde_json::json!({
        "path": relative.to_string_lossy(),
        "text": text.chars().take(NOTE_LIMIT).collect::<String>(),
        "cut": cut,
    }))
}

fn folder_notes(space: &Directory, folder: &str) -> Vec<serde_json::Value> {
    let mut names: Vec<String> = space
        .entries(Path::new(folder))
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, directory)| !directory)
        .filter_map(|(name, _)| name.into_string().ok())
        .filter(|name| name.ends_with(".md") && !name.starts_with('.'))
        .collect();
    names.sort();
    names
        .iter()
        .take(NOTE_FILES)
        .filter_map(|name| note(space, &Path::new(folder).join(name)))
        .collect()
}

fn notes(server: &Vivarium, work: &Directory) -> CallToolResult {
    let Ok(layers) = Layers::open(work) else {
        return refused("the author's layers cannot be opened");
    };
    let Some(space) = layers.directory(AgentLayer::Space) else {
        return refused("the author space cannot be opened");
    };
    let agents = note(space, Path::new("AGENTS.md"));
    let voice = folder_notes(space, "voice");
    let practice = folder_notes(space, "practice");
    let read = agents
        .iter()
        .chain(&voice)
        .chain(&practice)
        .filter_map(|note| note["path"].as_str().map(str::to_owned));
    server.note(read);
    answer(
        serde_json::json!({ "agents": agents, "voice": voice, "practice": practice }).to_string(),
    )
}
