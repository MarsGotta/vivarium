//! What the assistants read about the story as a whole: where it stands, the author's voice, the work's
//! documents, who knows what, what the author already decided and how a part reads in numbers.
//!
//! Every answer is derived from the author's files and the rebuildable cache, summarised and capped:
//! the full texts stay behind `read_branch` and `read_root`. Nothing here writes, and what the assistants
//! conclude from it stays a proposal.

pub(crate) use crate::team::tools::story::canon::AS_DATA;
pub(crate) use crate::team::tools::story::facts::branches_listing;
pub(crate) use crate::team::tools::story::facts::parts_naming;
pub(crate) use crate::team::tools::story::facts::roots_listing;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::base::trouble_log::Offset;
use crate::kit::VoiceKind;
use crate::kit::payload::RootType;
use crate::roots;
use crate::store::Directory;
use crate::team::tools::calls::{answer, empty_schema, parse, read_tool, refused, schema};
use crate::team::tools::server::Vivarium;
use crate::team::tools::story;
use crate::tree::{self, Locations};

pub(crate) const READ_STORY_STATE: &str = "read_story_state";
pub(crate) const READ_VOICE: &str = "read_voice";
const READ_WORK_DOCUMENT: &str = "read_work_document";
const READ_KNOWLEDGE: &str = "read_knowledge";
const READ_DECISIONS: &str = "read_decisions";
const READ_TREE: &str = "read_tree";
const READ_DISCOVERIES: &str = "read_discoveries";
const READ_COMMENTS: &str = "read_comments";
const READ_MARKS: &str = "read_marks";
const READ_NOTEBOOK: &str = "read_notebook";
const READ_CRAFT_METRICS: &str = "read_craft_metrics";
pub(crate) const READ_TIMELINE: &str = "read_timeline";
const LIST_SCENES: &str = "list_scenes";
const READ_SCENE: &str = "read_scene";
const READ_STYLE: &str = "read_style";
const READ_PREFERENCES: &str = "read_preferences";
pub(crate) const SEARCH_CANON: &str = "search_canon";
pub(crate) const READ_CANON: &str = "read_canon";
const READ_SCENE_CHECKS: &str = "read_scene_checks";
const READ_CHARACTER_FUNCTIONS: &str = "read_character_functions";
const READ_SETUPS: &str = "read_setups";
pub(crate) const READ_TASK_CONTEXT: &str = "read_task_context";

/// The threads the story has opened and not closed, one line each, for «dónde estás»: the name and
/// where it was planted.
pub(crate) fn open_thread_lines(server: &Vivarium) -> Vec<String> {
    let Ok(ctx) = Ctx::new(server) else {
        return Vec::new();
    };
    story::timeline::open_threads(&ctx)["open"]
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
pub(crate) const TASK_CONTEXT_LABEL: &str = "Contexto de la tarea";

/// The context of `task` on `branch`, in pieces, for the message that starts a run.
pub(crate) fn task_pieces(
    server: &Vivarium,
    task: &str,
    branch: &str,
) -> Result<story::pack::TaskPieces, String> {
    let ctx = Ctx::new(server).map_err(|_| "the story is not available".to_owned())?;
    story::pack::in_pieces(&ctx, task, branch)
}

/// What the engine lends the tools: the kit's data they cannot reach from the work's folder.
#[derive(Clone)]
pub(crate) struct Host {
    pub(crate) voice_kind: VoiceKind,
    pub(crate) root_types: Arc<[RootType]>,
    /// The author's time zone, when the app said it.
    pub(crate) zone: Option<Offset>,
}

/// The work a call reads, with the author space around it.
pub(crate) struct Ctx<'a> {
    pub(crate) server: &'a Vivarium,
    pub(crate) work: &'a Directory,
    pub(crate) host: &'a Host,
    pub(crate) space: PathBuf,
    /// The roots the author set to never go to the team. What is derived from one is left out where it is
    /// read, before its id is lost, and `call` looks once more at what goes out.
    pub(crate) never: BTreeSet<String>,
}

impl<'a> Ctx<'a> {
    pub(crate) fn new(server: &'a Vivarium) -> Result<Self, CallToolResult> {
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
            never: story::withheld::ids(work),
        })
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NotebookArgs {
    /// The kind of entry to list: decision, revision, note or a kind the kit adds. Leave it out for the
    /// newest of each.
    kind: Option<String>,
    /// The id of one entry, as a list, search_work or read_decisions gives it: that entry whole.
    id: Option<String>,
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
pub(crate) struct SearchCanonArgs {
    /// Who speaks: a name as the canon writes it, or an alias.
    pub(crate) speaker: Option<String>,
    /// To whom the line is said.
    pub(crate) addressee: Option<String>,
    /// Words the line holds, all of them, in any order.
    pub(crate) words: Option<String>,
    /// An episode or scene, by title or by its anchor.
    pub(crate) scene: Option<String>,
    /// One canon document from read_canon; leave it out to search all of them.
    pub(crate) document: Option<String>,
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
pub(crate) fn run_branch(server: &Vivarium) -> Option<String> {
    server
        .scope
        .as_ref()
        .map(|scope| scope.branch.clone())
        .or_else(|| {
            server
                .chat()
                .and_then(|chat| chat.part_now(server.work_dir()?))
        })
        .or_else(|| server.closing().map(|close| close.branch.clone()))
}

/// The graph of the roots as it stands at the branch `at`, or with the last thing said of each.
pub(crate) fn read_graph(
    work: &Directory,
    kit: &vivarium_core::Kit,
    (types, label): (&[RootType], Option<&str>),
    passage: &str,
    at: Option<String>,
) -> Option<roots::RootGraph> {
    let nodes = tree::scan_open(work, kit);
    let locations = Locations::read(work).ok();
    let telling = at.and_then(|branch| {
        let at = nodes.iter().position(|node| node.id == branch)?;
        Some(roots::Telling::new(&nodes, locations.as_ref()?, at))
    });
    roots::RootGraph::read_at(work, types, label, passage, telling.as_ref())
}

/// The snapshot every run opens with. It is offered wherever `list_branches` is.
pub(crate) fn state_tool() -> Tool {
    read_tool(
        READ_STORY_STATE,
        "Use this first to see where the story stands: the tree with status and words, the current part and its open plan, «Dónde estamos» and whether it is out of date, open comments, pending proposals, health findings, what was planted and has not returned, and the open threads. Takes no arguments.",
        empty_schema(),
    )
}

/// The reads that give a run the author's voice, the work's documents, the knowledge, the decisions and
/// the craft numbers. Every editorial run has them.
pub(crate) fn context_tools() -> Option<Vec<Tool>> {
    let mut tools = vec![
        read_tool(
            READ_VOICE,
            "Use this before you write or judge the author's style. Gives how they write today, the ideal voice with marked passages, the gaps between them with examples, what they confirmed or declined, the practice guide's current line and whether polish is on. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_WORK_DOCUMENT,
            "Use this for what the author planned: the tone (keep to its dials, when it writes them, in what you propose), the Semilla or Zeed, the outline (Escaleta), the plan around a part and the author's working notes beside that plan. Takes an optional document (tone, seed, outline, plan or notes), which then comes whole, and for the plan and the notes an optional branch.",
            schema::<story::documents::WorkDocument>()?,
        ),
        read_tool(
            READ_KNOWLEDGE,
            "Use this before you let anyone say or know something: who knows what, computed from the roots and the branch order, with what is known only through a draft, not yet published (or approved, where the work comes out together), marked. Takes a branch (at that point), or a root (who knows it and what it knows; reader is whoever reads).",
            schema::<KnowledgeArgs>()?,
        ),
        read_tool(
            READ_DECISIONS,
            "Use this before you propose anything or assert what happens: what the author accepted or rejected of comments and proposals, and the plot decisions in force, with the retired phrases of the versions they replaced. Never propose again what was refused, nor write a retired phrase. Takes no arguments, or from to read older answers.",
            schema::<story::decisions::Older>()?,
        ),
        read_tool(
            READ_NOTEBOOK,
            "Use this for the author's own notes on the work: the decisions taken, the dated notes on revisions of its parts, loose notes that decide nothing and whatever else it keeps, such as who knows what. Newest first, each with how it begins. Takes an optional kind to list every entry of it, or the id of one entry to read it whole: do that before you rely on one.",
            schema::<NotebookArgs>()?,
        ),
        read_tool(
            READ_CRAFT_METRICS,
            "Use this when rhythm or repetition matters: sentence rhythm, flat stretches, repeated and tracked words and the rest of the craft numbers of one part, next to the author's baseline over earlier published (or approved, where the work comes out together) parts. Takes a branch of the publishable level.",
            schema::<CraftArgs>()?,
        ),
        read_tool(
            READ_TIMELINE,
            "Use this when the question is about when something happened: the events in story time, each with its time in the author's words and the parts that tell it, drafts marked. Takes no arguments.",
            empty_schema(),
        ),
    ];
    tools.extend(shown_tools()?);
    tools.extend(scene_style_tools()?);
    tools.extend(story::functions::tools()?);
    Some(tools)
}

/// The reads of what the app shows: the tree, the discoveries, the comments and the marks.
fn shown_tools() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            READ_TREE,
            "Use this to know how the work is set up: the names of its levels, whether it comes out in installments, the questions of the Zeed, the dials of the Tone, and each template with its properties, what each holds and its options. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_DISCOVERIES,
            "Use this for Descubrimientos as the app shows it: by moment who finds out what and in which part, what is planned, what each believes until then, the clues, what waits without a part and what does not add up. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_COMMENTS,
            "Use this to read the comments on a part, open and resolved, with their threads. One marked forHerself is a note the author keeps for herself on a passage: never answer it, propose closing it or count it as open. Without a part: what waits in the tray for the author to decide, and how many comments each part has open.",
            schema::<story::whole::Comments>()?,
        ),
        read_tool(
            READ_MARKS,
            "Use this for what the app marks by itself. With a part: the language rules it breaks, the caps and dialect it goes past and what it repeats. Without one: the health of the work, her dictionary and the rules she turned off.",
            schema::<story::whole::Marks>()?,
        ),
    ])
}

/// The reads of the scenes, the author's style and their preferences.
fn scene_style_tools() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            LIST_SCENES,
            "Use this to find a scene: the scenes of each part in order, each with its id (none until the author refers to it), when and where it happens, who is present, its kind and its first words. Takes an optional branch.",
            schema::<ListScenesArgs>()?,
        ),
        read_tool(
            READ_SCENE,
            "Use this to read one scene: its prose, its data and the scenes before and after it. Takes the scene's id from list_scenes, or a branch and the scene's index when it has no id yet.",
            schema::<ReadSceneArgs>()?,
        ),
        read_tool(
            READ_STYLE,
            "Use this to check a text against the author's limits: the caps, the work's dialect and, for a branch, where it goes past them, forms outside that dialect and what the work repeats across parts. Computed by Vivarium, so trust it. Takes an optional branch.",
            schema::<StyleArgs>()?,
        ),
        read_tool(
            READ_PREFERENCES,
            "Use this before you write, draft or review: the author's preference rules, each with a before and an after example, from what they corrected before. Takes an optional kind of passage.",
            schema::<PreferencesArgs>()?,
        ),
        read_tool(
            SEARCH_CANON,
            "Use this before you assert what was said, to whom, or what the Material holds: it searches the Material and the canon and gives each line with its anchor, who says it, to whom and where. Takes any of who says it, to whom, words, a place in a document and a document.",
            schema::<SearchCanonArgs>()?,
        ),
        read_tool(
            READ_CANON,
            "Use this to read the Material and the canon in order: with no arguments, the list of documents and what each one is; with a document, its sections and a run of its lines with their anchors (narrow it to a section or start at a line). A line that does not say who speaks says so; never fill it in from memory.",
            schema::<ReadCanonArgs>()?,
        ),
        read_tool(
            READ_SCENE_CHECKS,
            "Use this when checking continuity: the scenes in story order and Vivarium's warnings about them (told out of order, a time or nickname that does not fit, something known too early), each with its quote and a proposed fix. Takes an optional branch.",
            schema::<SceneChecksArgs>()?,
        ),
        read_tool(
            READ_TASK_CONTEXT,
            "Use this when the message you started with does not already carry it, before you write, review, plan or close a part: one capped answer with what the task needs around it, each piece naming the read that gives it whole. Takes the task (write, review, plan, close or chat), the part's branch and, optionally, a scene id.",
            schema::<story::pack::TaskContextArgs>()?,
        ),
    ])
}

/// The reads of the scenes, for the run that checks who is present in them.
pub(crate) fn presence_tools() -> Option<Vec<Tool>> {
    let mut tools = scene_style_tools()?;
    tools.retain(|tool| matches!(tool.name.as_ref(), LIST_SCENES | READ_SCENE));
    Some(tools)
}

/// The two reads of the canon, for the run that attributes its lines.
pub(crate) fn canon_tools() -> Option<Vec<Tool>> {
    let mut tools = context_tools()?;
    tools.retain(|tool| matches!(tool.name.as_ref(), SEARCH_CANON | READ_CANON));
    Some(tools)
}

/// Whether `name` is one of the story tools.
pub(crate) fn handles(name: &str) -> bool {
    matches!(
        name,
        READ_STORY_STATE
            | READ_VOICE
            | READ_WORK_DOCUMENT
            | READ_KNOWLEDGE
            | READ_DECISIONS
            | READ_TREE
            | READ_DISCOVERIES
            | READ_COMMENTS
            | READ_MARKS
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
pub(crate) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let ctx = match Ctx::new(server) {
        Ok(ctx) => ctx,
        Err(refusal) => return refusal,
    };
    let result = match name {
        READ_STORY_STATE => no_arguments(&arguments).map(|()| story::state::snapshot(&ctx)),
        READ_VOICE => no_arguments(&arguments).and_then(|()| voice(&ctx)),
        READ_DECISIONS => parse::<story::decisions::Older>(arguments)
            .map(|older| story::decisions::read(&ctx, &older))
            .map_err(|_| "read_decisions takes from, a number, and nothing else".to_owned()),
        READ_TIMELINE => no_arguments(&arguments).and_then(|()| story::timeline::read(&ctx)),
        READ_SETUPS => no_arguments(&arguments).map(|()| story::setups::read(&ctx)),
        READ_TREE | READ_DISCOVERIES | READ_COMMENTS | READ_MARKS => {
            shown_reading(&ctx, name, arguments)
        }
        _ => with_arguments(&ctx, name, arguments),
    };
    if !ctx.work.is_current() {
        return refused("the open work has moved");
    }
    match result {
        Ok(value) => told(&ctx, name, value),
        Err(why) => refused(why),
    }
}

/// The answer without what the author keeps from the team.
fn told(ctx: &Ctx<'_>, name: &str, mut value: serde_json::Value) -> CallToolResult {
    if story::withheld::is_about(&value, &ctx.never) {
        return refused("the author set that root to never go to the team");
    }
    story::withheld::take_out(&mut value, &ctx.never);
    note_reading(ctx.server, name);
    answer(value.to_string())
}

/// What the app shows of the tree, the discoveries, the comments and the marks.
fn shown_reading(
    ctx: &Ctx<'_>,
    name: &str,
    arguments: JsonObject,
) -> Result<serde_json::Value, String> {
    match name {
        READ_TREE => no_arguments(&arguments).and_then(|()| story::whole::tree(ctx)),
        READ_DISCOVERIES => no_arguments(&arguments).and_then(|()| story::whole::discoveries(ctx)),
        READ_COMMENTS => parse::<story::whole::Comments>(arguments)
            .map_err(|_| "read_comments takes an optional branch".to_owned())
            .and_then(|asked| story::whole::comments(ctx, &asked)),
        _ => parse::<story::whole::Marks>(arguments)
            .map_err(|_| "read_marks takes an optional branch".to_owned())
            .and_then(|asked| story::whole::marks(ctx, &asked)),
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
            .map_err(|_| "read_notebook takes an optional kind, or the id of one entry".to_owned())
            .and_then(|asked| {
                story::notebook::read(ctx, asked.kind.as_deref(), asked.id.as_deref())
            }),
        READ_CHARACTER_FUNCTIONS => parse::<FunctionArgs>(arguments)
            .map_err(|_| "read_character_functions takes an optional character root id".to_owned())
            .and_then(|asked| story::functions::read(ctx, asked.character.as_deref())),
        READ_WORK_DOCUMENT => parse::<story::documents::WorkDocument>(arguments)
            .map_err(|_| {
                "read_work_document takes tone, seed, outline, plan or notes, and a branch"
                    .to_owned()
            })
            .and_then(|asked| story::documents::read(ctx, &asked)),
        READ_KNOWLEDGE => parse::<KnowledgeArgs>(arguments)
            .map_err(|_| "read_knowledge takes a branch, a root or a scene".to_owned())
            .and_then(|asked| match (&asked.scene, asked.index) {
                (None, None) => story::knowledge::read(ctx, asked.branch, asked.root),
                _ if asked.root.is_some() => {
                    Err("read_knowledge takes a branch, a root or a scene".to_owned())
                }
                _ => story::checks::ledger_at(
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
            .and_then(|asked| story::checks::read(ctx, asked.branch.as_deref())),
        LIST_SCENES => parse::<ListScenesArgs>(arguments)
            .map_err(|_| "list_scenes takes an optional branch".to_owned())
            .and_then(|asked| story::scenes::list(ctx, asked.branch.as_deref())),
        READ_SCENE => parse::<ReadSceneArgs>(arguments)
            .map_err(|_| "read_scene takes a scene id, or a branch and an index".to_owned())
            .and_then(|asked| {
                story::scenes::read(
                    ctx,
                    asked.scene.as_deref(),
                    asked.branch.as_deref(),
                    asked.index,
                )
            }),
        READ_STYLE => parse::<StyleArgs>(arguments)
            .map_err(|_| "read_style takes an optional branch".to_owned())
            .and_then(|asked| story::style::read_style(ctx, asked.branch)),
        READ_TASK_CONTEXT => parse::<story::pack::TaskContextArgs>(arguments)
            .map_err(|_| {
                "read_task_context takes a task, a branch and an optional scene".to_owned()
            })
            .and_then(|asked| story::pack::read(ctx, &asked)),
        READ_PREFERENCES => parse::<PreferencesArgs>(arguments)
            .map_err(|_| "read_preferences takes an optional scene".to_owned())
            .map(|asked| story::style::read_preferences(ctx, asked.scene)),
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
            .and_then(|asked| story::canon::search(ctx, asked)),
        READ_CANON => parse::<ReadCanonArgs>(arguments)
            .map_err(|_| "read_canon takes a document, a scene or a line to start at".to_owned())
            .and_then(|asked| story::canon::read(ctx, asked.document, asked.scene, asked.from)),
        _ => parse::<CraftArgs>(arguments)
            .map_err(|_| "read_craft_metrics takes a branch".to_owned())
            .and_then(|asked| story::craft::read(ctx, &asked.branch)),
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

/// What the chat calls each of these reads when it shows the author what it read.
const READ_LABELS: &[(&str, &str)] = &[
    (READ_STORY_STATE, "Estado de la historia"),
    (READ_VOICE, "Voz"),
    (READ_WORK_DOCUMENT, "Documentos de la obra"),
    (READ_KNOWLEDGE, "Descubrimientos"),
    (READ_DECISIONS, "Decisiones"),
    (READ_TREE, "Árbol"),
    (READ_COMMENTS, "Comentarios"),
    (READ_MARKS, "Marcas y salud"),
    (READ_DISCOVERIES, "Descubrimientos"),
    (READ_NOTEBOOK, "Cuaderno"),
    (READ_TIMELINE, "Cronología"),
];

/// What the chat shows the author it read, for the story tools.
fn note_reading(server: &Vivarium, name: &str) {
    let label = READ_LABELS
        .iter()
        .find(|(tool, _)| *tool == name)
        .map_or_else(|| scene_style_label(name), |(_, label)| label);
    server.note([label.to_owned()]);
}

fn voice(ctx: &Ctx<'_>) -> Result<serde_json::Value, String> {
    let described = match ctx.server.closing() {
        Some(close) => (close.read_voice)(ctx.work),
        None => crate::voice::describe(&ctx.space, &ctx.server.kit, &ctx.host.voice_kind, ctx.work),
    };
    described
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
}

/// The day, as `YYYY-MM-DD`, of a moment given in seconds since 1970, on the author's calendar: by her time zone's offset
/// at that moment, or by the one her clock says `now` when the zone was not told.
fn day(seconds: u64, zone: Option<Offset>, now: &str) -> String {
    let seconds = i64::try_from(seconds).unwrap_or(0);
    let offset = zone.map_or_else(|| offset_of(now), |zone| zone(seconds));
    vivarium_core::CalendarDay::of_moment(seconds, offset).iso()
}

impl Vivarium {
    /// The day of a moment on the author's calendar, as the tools tell it.
    pub(super) fn day_of(&self, seconds: u64) -> String {
        let zone = self.story.as_ref().and_then(|host| host.zone);
        day(seconds, zone, &(self.now)())
    }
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
/// `text` in at most `limit` characters, with a mark where it was cut.
pub(crate) fn shortened(text: &str, limit: usize) -> String {
    match clip(text, limit) {
        (text, false) => text,
        (text, true) => format!("{}…", text.trim_end()),
    }
}

pub(crate) fn clip(text: &str, limit: usize) -> (String, bool) {
    let mut chars = text.chars();
    let kept: String = chars.by_ref().take(limit).collect();
    (kept, chars.next().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E165: a work that writes no dialogue is told of no dialect of one.
    #[test]
    fn e165_a_work_without_dialogue_is_told_no_dialect_of_it() {
        let caps = vivarium_core::Caps::default();
        let without = style::caps_json(&caps, false);
        assert!(without.get("dialogueDialect").is_none(), "{without}");
        assert!(
            style::caps_json(&caps, true)
                .get("dialogueDialect")
                .is_some()
        );
    }

    #[test]
    fn a_moment_is_told_with_the_day_of_the_authors_calendar() {
        // 2026-12-11T23:30:00Z is half past midnight of the 12th in Madrid.
        let moment = 1_797_031_800;
        assert_eq!(day(moment, None, "2026-12-12T09:00:00+01:00"), "2026-12-12");
        assert_eq!(day(moment, None, "2026-12-12T03:00:00-05:00"), "2026-12-11");
        assert_eq!(day(moment, None, "2026-12-12T08:00:00Z"), "2026-12-11");
    }

    #[test]
    fn a_moment_the_other_side_of_a_clock_change_keeps_its_own_day() {
        // Madrid goes from +02:00 to +01:00 on 2026-10-25T01:00:00Z. 2026-10-24T22:30:00Z is half past midnight of the 25th
        // there, and was told as the 24th by a clock that reads +01:00 in December.
        fn madrid(at: i64) -> i32 {
            if at < 1_792_890_000 { 7_200 } else { 3_600 }
        }
        let told = day(1_792_881_000, Some(madrid), "2026-12-12T09:00:00+01:00");
        assert_eq!(told, "2026-10-25");
    }
}

mod around;
mod canon;
mod checks;
mod craft;
mod decisions;
mod discovered;
mod documents;
mod facts;
mod functions;
mod knowledge;
mod naming;
mod notebook;
mod pack;
mod scenes;
mod setups;
mod state;
mod style;
mod timeline;
mod whole;
mod withheld;
