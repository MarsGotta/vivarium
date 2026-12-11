//! What the agents read about the story as a whole: where it stands, the author's voice, the work's
//! documents, who knows what, what the author already decided and how a part reads in numbers.
//!
//! Every answer is derived from the author's files and the rebuildable cache, summarised and capped:
//! the full texts stay behind `read_branch` and `read_root`. Nothing here writes, and what the agents
//! conclude from it stays a proposal.

mod craft;
mod decisions;
mod documents;
mod facts;
mod knowledge;
mod state;
mod timeline;

use std::path::PathBuf;
use std::sync::Arc;

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;

pub(super) use facts::{branches_listing, roots_listing};

use super::Vivarium;
use super::tools::{answer, empty_schema, parse, read_tool, refused, schema};
use crate::kit::VoiceKind;
use crate::payload::RootType;
use crate::store::Directory;

pub(super) const READ_STORY_STATE: &str = "read_story_state";
pub(super) const READ_VOICE: &str = "read_voice";
const READ_WORK_DOCUMENT: &str = "read_work_document";
const READ_KNOWLEDGE: &str = "read_knowledge";
const READ_DECISIONS: &str = "read_decisions";
const READ_CRAFT_METRICS: &str = "read_craft_metrics";
pub(super) const READ_TIMELINE: &str = "read_timeline";

/// What the engine lends the tools: the kit's data they cannot reach from the work's folder.
#[derive(Clone)]
pub(crate) struct Host {
    pub(crate) voice_kind: VoiceKind,
    pub(crate) root_types: Arc<[RootType]>,
}

/// The work a call reads, with the author space around it.
pub(super) struct Ctx<'a> {
    pub(super) server: &'a Vivarium,
    pub(super) work: &'a Directory,
    pub(super) host: &'a Host,
    pub(super) space: PathBuf,
}

impl<'a> Ctx<'a> {
    pub(super) fn new(server: &'a Vivarium) -> Result<Self, CallToolResult> {
        let work = server
            .work_dir()
            .ok_or_else(|| refused("the open work has moved"))?;
        let host = server
            .story
            .as_deref()
            .ok_or_else(|| refused("the story is not available in this run"))?;
        let space = work
            .path()
            .parent()
            .ok_or_else(|| refused("the work has no author space"))?
            .to_path_buf();
        Ok(Self {
            server,
            work,
            host,
            space,
        })
    }
}

#[derive(Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
enum DocumentName {
    Tone,
    Seed,
    Outline,
    Plan,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WorkDocument {
    /// tone, seed (the Semilla or Zeed), outline (the Escaleta) or plan (the plan of the current
    /// episode). Leave it out to read all of them.
    document: Option<DocumentName>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct KnowledgeArgs {
    /// A branch identifier from list_branches: who knows what at that point of the story.
    branch: Option<String>,
    /// A root id from list_roots: what that root knows, or who knows it, scope after scope.
    root: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CraftArgs {
    /// A branch identifier of the publishable level, as list_branches gives it.
    branch: String,
}

/// Where a run is working, when it is working on a branch.
pub(super) fn run_branch(server: &Vivarium) -> Option<String> {
    server
        .scope
        .as_ref()
        .map(|scope| scope.branch.clone())
        .or_else(|| server.chat.as_ref().map(|chat| chat.branch.id.clone()))
        .or_else(|| server.close.as_ref().map(|close| close.branch.clone()))
}

/// The snapshot every run opens with. It is offered wherever `list_branches` is.
pub(super) fn state_tool() -> Tool {
    read_tool(
        READ_STORY_STATE,
        "One deterministic snapshot of where the story stands: the ordered tree with level, status, words and last-saved date; the current part and the open plan of its episode; «Dónde estamos» and whether it is older than the latest published branch; open comments by label; pending proposals; the health findings that affect the story; and what was planted and has not returned, and the threads the story has left open. Call it first. Takes no arguments.",
        empty_schema(),
    )
}

/// The reads that give a run the author's voice, the work's documents, the knowledge, the decisions and
/// the craft numbers. Every editorial run has them.
pub(super) fn context_tools() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            READ_VOICE,
            "Reads the author's voice: how they write today, the ideal voice with their marked passages (work and place), the gaps between them with an example quote and part each, what they confirmed or declined of the voice comments, the practice guide's current line, and whether polish is on. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_WORK_DOCUMENT,
            "Reads the work's own documents: the tone, the Semilla or Zeed, the outline (Escaleta) and the plan of the current episode. Takes an optional document: tone, seed, outline or plan.",
            schema::<WorkDocument>()?,
        ),
        read_tool(
            READ_KNOWLEDGE,
            "Who knows what, computed from the roots' declarations and the branch order, with what is known only through an unpublished draft marked. Takes a branch (who knows what at that point) or a root (what it knows, or who knows it, scope after scope).",
            schema::<KnowledgeArgs>()?,
        ),
        read_tool(
            READ_DECISIONS,
            "What the author already accepted or rejected of comments and proposals, newest first and capped. Do not propose again what they refused. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_CRAFT_METRICS,
            "The craft numbers of one part (sentence rhythm, flat stretches, repeated and tracked words, dialogue) next to the author's baseline over their earlier published parts. Takes a branch of the publishable level.",
            schema::<CraftArgs>()?,
        ),
        read_tool(
            READ_TIMELINE,
            "The story's events in story time: each with its in-story time in the author's words, whether its place came from those words or from the author's arrangement, and the parts that tell it (drafts marked), capped and summarised. Takes no arguments.",
            empty_schema(),
        ),
    ])
}

/// Whether `name` is one of the story tools.
pub(super) fn handles(name: &str) -> bool {
    matches!(
        name,
        READ_STORY_STATE
            | READ_VOICE
            | READ_WORK_DOCUMENT
            | READ_KNOWLEDGE
            | READ_DECISIONS
            | READ_CRAFT_METRICS
            | READ_TIMELINE
    )
}

/// What the story tool called `name` answers with.
pub(super) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let ctx = match Ctx::new(server) {
        Ok(ctx) => ctx,
        Err(refusal) => return refusal,
    };
    let result = match name {
        READ_STORY_STATE => no_arguments(&arguments).map(|()| state::snapshot(&ctx)),
        READ_VOICE => no_arguments(&arguments).and_then(|()| voice(&ctx)),
        READ_DECISIONS => no_arguments(&arguments).map(|()| decisions::read(&ctx)),
        READ_TIMELINE => no_arguments(&arguments).and_then(|()| timeline::read(&ctx)),
        _ => with_arguments(&ctx, name, arguments),
    };
    if !ctx.work.is_current() {
        return refused("the open work has moved");
    }
    match result {
        Ok(value) => {
            note_reading(server, name);
            answer(value.to_string())
        }
        Err(why) => refused(why),
    }
}

fn no_arguments(arguments: &JsonObject) -> Result<(), String> {
    if arguments.is_empty() {
        Ok(())
    } else {
        Err("that tool takes no arguments".to_owned())
    }
}

/// The story tools that are asked for something.
fn with_arguments(
    ctx: &Ctx<'_>,
    name: &str,
    arguments: JsonObject,
) -> Result<serde_json::Value, String> {
    match name {
        READ_WORK_DOCUMENT => parse::<WorkDocument>(arguments)
            .map_err(|_| "read_work_document takes tone, seed, outline or plan".to_owned())
            .and_then(|asked| documents::read(ctx, asked.document.as_ref())),
        READ_KNOWLEDGE => parse::<KnowledgeArgs>(arguments)
            .map_err(|_| "read_knowledge takes a branch or a root".to_owned())
            .and_then(|asked| knowledge::read(ctx, asked.branch, asked.root)),
        _ => parse::<CraftArgs>(arguments)
            .map_err(|_| "read_craft_metrics takes a branch".to_owned())
            .and_then(|asked| craft::read(ctx, &asked.branch)),
    }
}

/// What the chat shows the author it read, for the story tools.
fn note_reading(server: &Vivarium, name: &str) {
    let label = match name {
        READ_STORY_STATE => "Estado de la historia",
        READ_VOICE => "Voz",
        READ_WORK_DOCUMENT => "Documentos de la obra",
        READ_KNOWLEDGE => "Quién sabe qué",
        READ_DECISIONS => "Decisiones",
        READ_TIMELINE => "Cronología",
        _ => "Oficio",
    };
    if let Some(chat) = &server.chat {
        chat.reading([label.to_owned()]);
    }
}

fn voice(ctx: &Ctx<'_>) -> Result<serde_json::Value, String> {
    let described = match &ctx.server.close {
        Some(close) => (close.read_voice)(ctx.work),
        None => crate::voice::describe(
            &ctx.space,
            &mut crate::store::Store::default(),
            &ctx.server.kit,
            &ctx.host.voice_kind,
            ctx.work,
        ),
    };
    described
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
}

/// The date, as `YYYY-MM-DD`, of a moment given in seconds since 1970.
pub(super) fn day(seconds: u64) -> String {
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days - era * 146_097;
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let day_of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The first `limit` characters of `text`, and whether it was longer.
pub(super) fn clip(text: &str, limit: usize) -> (String, bool) {
    let mut chars = text.chars();
    let kept: String = chars.by_ref().take(limit).collect();
    (kept, chars.next().is_some())
}
