//! What the agents read about the story as a whole: where it stands, the author's voice, the work's
//! documents, who knows what, what the author already decided and how a part reads in numbers.
//!
//! Every answer is derived from the author's files and the rebuildable cache, summarised and capped:
//! the full texts stay behind `read_branch` and `read_root`. Nothing here writes, and what the agents
//! conclude from it stays a proposal.

mod canon;
mod checks;
mod craft;
mod decisions;
mod documents;
mod facts;
mod functions;
mod knowledge;
mod notebook;
mod pack;
mod scenes;
mod setups;
mod state;
mod style;
mod timeline;
mod withheld;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;

pub(super) use facts::{branches_listing, parts_naming, roots_listing};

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
const READ_NOTEBOOK: &str = "read_notebook";
const READ_CRAFT_METRICS: &str = "read_craft_metrics";
pub(super) const READ_TIMELINE: &str = "read_timeline";
const LIST_SCENES: &str = "list_scenes";
const READ_SCENE: &str = "read_scene";
const READ_STYLE: &str = "read_style";
const READ_PREFERENCES: &str = "read_preferences";
pub(super) const SEARCH_CANON: &str = "search_canon";
pub(super) const READ_CANON: &str = "read_canon";
const READ_SCENE_CHECKS: &str = "read_scene_checks";
const READ_CHARACTER_FUNCTIONS: &str = "read_character_functions";
const READ_SETUPS: &str = "read_setups";
pub(super) const READ_TASK_CONTEXT: &str = "read_task_context";

/// The threads the story has opened and not closed, one line each, for «dónde estás»: the name and
/// where it was planted.
pub(super) fn open_thread_lines(server: &Vivarium) -> Vec<String> {
    let Ok(ctx) = Ctx::new(server) else {
        return Vec::new();
    };
    timeline::open_threads(&ctx)["open"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|thread| {
            let name = thread["name"].as_str()?;
            Some(match thread["plantedIn"].as_str() {
                Some(part) => format!("{name} (planted in {part})"),
                None => name.to_owned(),
            })
        })
        .collect()
}

/// What the author is told was read when a message carries the context of its task.
pub(super) const TASK_CONTEXT_LABEL: &str = "Contexto de la tarea";

/// The context of `task` on `branch`, in pieces, for the message that starts a run.
pub(super) fn task_pieces(
    server: &Vivarium,
    task: &str,
    branch: &str,
) -> Result<pack::TaskPieces, String> {
    let ctx = Ctx::new(server).map_err(|_| "the story is not available".to_owned())?;
    pack::in_pieces(&ctx, task, branch)
}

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
    /// The roots the author set to never go to the team. What is derived from one is left out where it is
    /// read, before its id is lost, and `call` looks once more at what goes out.
    pub(super) never: BTreeSet<String>,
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
            never: withheld::ids(work),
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
struct NotebookArgs {
    /// The kind of entry to read: decision, revision or a kind the kit adds. Leave it out for all of them.
    kind: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct KnowledgeArgs {
    /// A branch identifier from list_branches: who knows what at that point of the story.
    branch: Option<String>,
    /// A root id from list_roots: what that root knows, or who knows it, scope after scope.
    root: Option<String>,
    /// A scene id from list_scenes: who knows what and whose nicknames are whose at that scene.
    scene: Option<String>,
    /// With a branch: the scene's place in the part, from 0, for a scene with no id yet.
    index: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SceneChecksArgs {
    /// A branch identifier from list_branches: only the warnings and scenes of that part. Leave it out for the whole work.
    branch: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CraftArgs {
    /// A branch identifier of the publishable level, as list_branches gives it.
    branch: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListScenesArgs {
    /// A branch identifier from list_branches: only the scenes of that part. Leave it out for every part.
    branch: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SearchCanonArgs {
    /// Who speaks: a name as the canon writes it, or an alias.
    pub(super) speaker: Option<String>,
    /// To whom the line is said.
    pub(super) addressee: Option<String>,
    /// Words the line holds, all of them, in any order.
    pub(super) words: Option<String>,
    /// An episode or scene, by title or by its anchor.
    pub(super) scene: Option<String>,
    /// One canon document from read_canon; leave it out to search all of them.
    pub(super) document: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StyleArgs {
    /// A branch identifier of the publishable level, as list_branches gives it. Leave it out to read
    /// only the caps.
    branch: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadSceneArgs {
    /// The id of a scene, as list_scenes gives it.
    scene: Option<String>,
    /// For a scene with no id yet: the part's branch identifier from list_branches...
    branch: Option<String>,
    /// ...and the scene's place in the part, from 0.
    index: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PreferencesArgs {
    /// The kind of scene the run is about (for example intimidad, pelea, víspera or conversación).
    /// Leave it out to read every rule.
    scene: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadCanonArgs {
    /// A canon document from read_canon with no arguments. Leave it out to list them.
    document: Option<String>,
    /// Only the lines of an episode or scene, by title or anchor.
    scene: Option<String>,
    /// Start at this line's anchor.
    from: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FunctionArgs {
    /// A character's root id from list_roots: only that character's strip. Leave it out for all.
    character: Option<String>,
}

/// Where a run is working, when it is working on a branch.
pub(super) fn run_branch(server: &Vivarium) -> Option<String> {
    server
        .scope
        .as_ref()
        .map(|scope| scope.branch.clone())
        .or_else(|| server.chat().map(|chat| chat.branch.id.clone()))
        .or_else(|| server.close.as_ref().map(|close| close.branch.clone()))
}

/// The snapshot every run opens with. It is offered wherever `list_branches` is.
pub(super) fn state_tool() -> Tool {
    read_tool(
        READ_STORY_STATE,
        "One deterministic snapshot of where the story stands: the ordered tree with title, type, status, words and last-saved date; the current part and the open plan around it; «Dónde estamos» and whether it is older than the latest published branch; open comments by label; pending proposals; the health findings that affect the story; and what was planted and has not returned, and the threads the story has left open. Call it first. Takes no arguments.",
        empty_schema(),
    )
}

/// The reads that give a run the author's voice, the work's documents, the knowledge, the decisions and
/// the craft numbers. Every editorial run has them.
pub(super) fn context_tools() -> Option<Vec<Tool>> {
    let mut tools = vec![
        read_tool(
            READ_VOICE,
            "Reads the author's voice: how they write today, the ideal voice with their marked passages (work and place), the gaps between them with an example quote and part each, what they confirmed or declined of the voice comments, the practice guide's current line, and whether polish is on. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_WORK_DOCUMENT,
            "Reads the work's own documents: the tone (with the position of each of its dials, from 0 to its scale, when the tone writes one: keep to them in what you propose), the Semilla or Zeed, the outline (Escaleta) and the plan around the current part. Takes an optional document: tone, seed, outline or plan.",
            schema::<WorkDocument>()?,
        ),
        read_tool(
            READ_KNOWLEDGE,
            "Who knows what, computed from the roots' declarations and the branch order, with what is known only through an unpublished draft marked. Takes a branch (who knows what at that point) or a root (what it knows, or who knows it, scope after scope).",
            schema::<KnowledgeArgs>()?,
        ),
        read_tool(
            READ_DECISIONS,
            "What the author already accepted or rejected of comments and proposals, newest first and capped, and the plot decisions they recorded: each with when and who decided it, what it replaced, the retired phrases that told the replaced version and the places that still tell it. Do not propose again what they refused, and never write a retired phrase. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_NOTEBOOK,
            "The work's notebook, its working memory apart from the roots the text names: the decisions the author took (what holds now, what it replaced, its retired phrases), the dated notes on revisions of its parts, and whatever else the kit keeps there (for narrative, who knows what). Newest first and capped. Takes an optional kind to read only one.",
            schema::<NotebookArgs>()?,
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
    ];
    tools.extend(scene_style_tools()?);
    tools.extend(functions::tools()?);
    Some(tools)
}

/// The reads of the scenes, the author's style and their preferences.
fn scene_style_tools() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            LIST_SCENES,
            "The scenes inside the parts: for each part, its scenes in order with the id the marker gives (none until the author refers to the scene), what the author said about each (when it happens in the story, where, who is present, what kind of scene it is) and its first words. Takes an optional branch to list only one part.",
            schema::<ListScenesArgs>()?,
        ),
        read_tool(
            READ_SCENE,
            "One scene's prose and data, capped. Takes the scene's id from list_scenes, or a branch and the scene's index when it has no id yet. Also says which scenes come before and after it.",
            schema::<ReadSceneArgs>()?,
        ),
        read_tool(
            READ_STYLE,
            "The author's style caps for this work (mean sentence length, uses of «como», chained «y», forbidden forms, words with a limit per part), the dialect of the work's dialogue, and, for a branch, where it goes past a cap, the dialogue forms outside the dialect (voseo or vosotros) and what the work repeats across parts (phrases told in several, a trait given to several characters). Computed by Vivarium: trust it, and propose changes for the author to decide. Takes an optional branch.",
            schema::<StyleArgs>()?,
        ),
        read_tool(
            READ_PREFERENCES,
            "The author's preference rules, each with a before and an after example and the kind of scene it applies to. Call it with the kind of scene you are writing, drafting or reviewing and follow what it returns: they are what the author corrected before. Takes an optional scene.",
            schema::<PreferencesArgs>()?,
        ),
        read_tool(
            SEARCH_CANON,
            "Searches the work's canon (transcripts and sources the work is built upon) for who said what to whom and where: each line comes with its anchor, speaker, addressee, words, source and scene. Check canon with this before you assert what a character said, to whom or in which source. Takes any of a speaker, an addressee, words, a scene and a document.",
            schema::<SearchCanonArgs>()?,
        ),
        read_tool(
            READ_CANON,
            "Reads the work's canon documents: with no arguments, the list; with a document, its scenes and a run of its lines with their anchors (narrow it with a scene or start at a line). Lines whose speaker is unknown say so; never fill them in from memory.",
            schema::<ReadCanonArgs>()?,
        ),
        read_tool(
            READ_SCENE_CHECKS,
            "The scenes in story order (by the time the author wrote in each scene) and the deterministic warnings Vivarium raises about them: a scene told after another that happens before it, an opening that contradicts the scene's time, a text outside the days the span around it covers, a character who says a nickname only others use, and one who refers to something before the scene where they learn it. Each warning has the quote, the place and a proposed fix. Takes an optional branch.",
            schema::<SceneChecksArgs>()?,
        ),
        read_tool(
            READ_TASK_CONTEXT,
            "The context pack of one task, in one call: what a run needs before it writes, reviews, plans or closes, and no more. Takes the task (write, review, plan, close or chat), the part's branch and, to narrow it to one scene, the scene's id. It gathers, capped and summarised and each with the read that gives it whole: the part and its scenes, the plan around the part and the outline slice, the end of the part before it, who knows what at that point, the open threads and what was planted and has not come back, the plot decisions in force with the phrases to avoid, the author's rules for the kind of scene, the caps and the dialect, the voice, and the canon lines of the characters present. Call it first.",
            schema::<pack::TaskContextArgs>()?,
        ),
    ])
}

/// The reads of the scenes, for the run that checks who is present in them.
pub(super) fn presence_tools() -> Option<Vec<Tool>> {
    let mut tools = scene_style_tools()?;
    tools.retain(|tool| matches!(tool.name.as_ref(), LIST_SCENES | READ_SCENE));
    Some(tools)
}

/// The two reads of the canon, for the run that attributes its lines.
pub(super) fn canon_tools() -> Option<Vec<Tool>> {
    let mut tools = context_tools()?;
    tools.retain(|tool| matches!(tool.name.as_ref(), SEARCH_CANON | READ_CANON));
    Some(tools)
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
            | READ_NOTEBOOK
            | READ_CRAFT_METRICS
            | READ_TIMELINE
            | LIST_SCENES
            | READ_SCENE
            | READ_STYLE
            | READ_PREFERENCES
            | SEARCH_CANON
            | READ_CANON
            | READ_SCENE_CHECKS
            | READ_CHARACTER_FUNCTIONS
            | READ_SETUPS
            | READ_TASK_CONTEXT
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
        READ_SETUPS => no_arguments(&arguments).map(|()| setups::read(&ctx)),
        _ => with_arguments(&ctx, name, arguments),
    };
    if !ctx.work.is_current() {
        return refused("the open work has moved");
    }
    match result {
        Ok(mut value) => {
            if withheld::is_about(&value, &ctx.never) {
                return refused("the author set that root to never go to the team");
            }
            withheld::take_out(&mut value, &ctx.never);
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
        READ_NOTEBOOK => parse::<NotebookArgs>(arguments)
            .map_err(|_| "read_notebook takes an optional kind".to_owned())
            .and_then(|asked| notebook::read(ctx, asked.kind.as_deref())),
        READ_CHARACTER_FUNCTIONS => parse::<FunctionArgs>(arguments)
            .map_err(|_| "read_character_functions takes an optional character root id".to_owned())
            .and_then(|asked| functions::read(ctx, asked.character.as_deref())),
        READ_WORK_DOCUMENT => parse::<WorkDocument>(arguments)
            .map_err(|_| "read_work_document takes tone, seed, outline or plan".to_owned())
            .and_then(|asked| documents::read(ctx, asked.document.as_ref())),
        READ_KNOWLEDGE => parse::<KnowledgeArgs>(arguments)
            .map_err(|_| "read_knowledge takes a branch, a root or a scene".to_owned())
            .and_then(|asked| match (&asked.scene, asked.index) {
                (None, None) => knowledge::read(ctx, asked.branch, asked.root),
                _ if asked.root.is_some() => {
                    Err("read_knowledge takes a branch, a root or a scene".to_owned())
                }
                _ => checks::ledger_at(
                    ctx,
                    asked.scene.as_deref(),
                    asked.branch.as_deref(),
                    asked.index,
                ),
            }),
        _ => scene_arguments(ctx, name, arguments),
    }
}

/// The story tools that are asked for the scenes, the author's style and their preferences.
fn scene_arguments(
    ctx: &Ctx<'_>,
    name: &str,
    arguments: JsonObject,
) -> Result<serde_json::Value, String> {
    match name {
        READ_SCENE_CHECKS => parse::<SceneChecksArgs>(arguments)
            .map_err(|_| "read_scene_checks takes an optional branch".to_owned())
            .and_then(|asked| checks::read(ctx, asked.branch.as_deref())),
        LIST_SCENES => parse::<ListScenesArgs>(arguments)
            .map_err(|_| "list_scenes takes an optional branch".to_owned())
            .and_then(|asked| scenes::list(ctx, asked.branch.as_deref())),
        READ_SCENE => parse::<ReadSceneArgs>(arguments)
            .map_err(|_| "read_scene takes a scene id, or a branch and an index".to_owned())
            .and_then(|asked| {
                scenes::read(
                    ctx,
                    asked.scene.as_deref(),
                    asked.branch.as_deref(),
                    asked.index,
                )
            }),
        READ_STYLE => parse::<StyleArgs>(arguments)
            .map_err(|_| "read_style takes an optional branch".to_owned())
            .and_then(|asked| style::read_style(ctx, asked.branch)),
        READ_TASK_CONTEXT => parse::<pack::TaskContextArgs>(arguments)
            .map_err(|_| {
                "read_task_context takes a task, a branch and an optional scene".to_owned()
            })
            .and_then(|asked| pack::read(ctx, &asked)),
        READ_PREFERENCES => parse::<PreferencesArgs>(arguments)
            .map_err(|_| "read_preferences takes an optional scene".to_owned())
            .map(|asked| style::read_preferences(ctx, asked.scene)),
        _ => canon_arguments(ctx, name, arguments),
    }
}

/// The story tools that are asked for the canon, and the craft numbers.
fn canon_arguments(
    ctx: &Ctx<'_>,
    name: &str,
    arguments: JsonObject,
) -> Result<serde_json::Value, String> {
    match name {
        SEARCH_CANON => parse::<SearchCanonArgs>(arguments)
            .map_err(|_| {
                "search_canon takes a speaker, an addressee, words, a scene or a document"
                    .to_owned()
            })
            .and_then(|asked| canon::search(ctx, asked)),
        READ_CANON => parse::<ReadCanonArgs>(arguments)
            .map_err(|_| "read_canon takes a document, a scene or a line to start at".to_owned())
            .and_then(|asked| canon::read(ctx, asked.document, asked.scene, asked.from)),
        _ => parse::<CraftArgs>(arguments)
            .map_err(|_| "read_craft_metrics takes a branch".to_owned())
            .and_then(|asked| craft::read(ctx, &asked.branch)),
    }
}

/// What the chat shows the author it read of the scenes and their style.
fn scene_style_label(name: &str) -> &'static str {
    match name {
        SEARCH_CANON | READ_CANON => "Canon",
        LIST_SCENES | READ_SCENE | READ_SCENE_CHECKS => "Escenas",
        READ_CHARACTER_FUNCTIONS | READ_SETUPS => "Personajes y desenlaces",
        READ_STYLE => "Topes y dialecto",
        READ_PREFERENCES => "Preferencias",
        READ_TASK_CONTEXT => TASK_CONTEXT_LABEL,
        _ => "Oficio",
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
        READ_NOTEBOOK => "Cuaderno",
        READ_TIMELINE => "Cronología",
        _ => scene_style_label(name),
    };
    server.note([label.to_owned()]);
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

/// The day, as `YYYY-MM-DD`, of a moment given in seconds since 1970, on the calendar of the author whose
/// clock says `now`.
pub(super) fn day(seconds: u64, now: &str) -> String {
    let seconds = i64::try_from(seconds).unwrap_or(0);
    vivarium_core::CalendarDay::of_moment(seconds, offset_of(now)).iso()
}

/// The seconds east of UTC an ISO 8601 instant is written in: `+01:00` at its end, or none.
fn offset_of(now: &str) -> i32 {
    let read = || {
        let offset = now.get(now.len().checked_sub(6)?..)?;
        let sign = match offset.get(..1)? {
            "+" => 1,
            "-" => -1,
            _ => return None,
        };
        let (hours, minutes) = offset.get(1..)?.split_once(':')?;
        Some(sign * (hours.parse::<i32>().ok()? * 3_600 + minutes.parse::<i32>().ok()? * 60))
    };
    read().unwrap_or(0)
}

/// The first `limit` characters of `text`, and whether it was longer.
pub(super) fn clip(text: &str, limit: usize) -> (String, bool) {
    let mut chars = text.chars();
    let kept: String = chars.by_ref().take(limit).collect();
    (kept, chars.next().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_told_with_the_day_of_the_authors_calendar() {
        // 2026-12-11T23:30:00Z is half past midnight of the 12th in Madrid.
        let moment = 1_797_031_800;
        assert_eq!(day(moment, "2026-12-12T09:00:00+01:00"), "2026-12-12");
        assert_eq!(day(moment, "2026-12-12T03:00:00-05:00"), "2026-12-11");
        assert_eq!(day(moment, "2026-12-12T08:00:00Z"), "2026-12-11");
    }
}
