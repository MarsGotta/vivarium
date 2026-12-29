//! The tools the server offers, and what each one does.
//!
//! The list is an allowlist of work reads, review progress and comment proposals.
//! Nothing here writes prose, a root or any file other than a branch's comments file, and every read
//! answers with what the files hold as they are saved.

use std::sync::Arc;

use rmcp::model::{CallToolResult, ContentBlock, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::Deserialize;
use vivarium_core::split;

use super::{
    agent_tools, chat, draft, faults, graph_tools, memory_tools, review::Discussion, search_tools,
    server::Vivarium, skill_tools, story,
};
use crate::comments::{CommentLabel, Proposal};
use crate::engine::EngineEvent;
use crate::payload::CommentCreated;
use crate::roots;
use crate::tree;

const LIST_BRANCHES: &str = "list_branches";
const READ_BRANCH: &str = "read_branch";
const READ_WHERE_WE_ARE: &str = "read_where_we_are";
const LIST_ROOTS: &str = "list_roots";
const READ_ROOT: &str = "read_root";
const BEGIN_LENS: &str = "begin_lens";
const PROPOSE_COMMENT: &str = "propose_comment";
const LIST_LEGACY_FILES: &str = "list_legacy_files";
const READ_LEGACY_FILE: &str = "read_legacy_file";
const PROPOSE_GROUP: &str = "propose_group";
const READ_THREAD: &str = "read_thread";
const REPLY: &str = "reply_to_comment";
const PROPOSE_ATTRIBUTION: &str = "propose_attribution";
const PROPOSE_PRESENCE: &str = "propose_presence";

/// What `read_branch` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadBranch {
    /// The branch's identifier, as `list_branches` gives it.
    branch: String,
    /// "list" for the versions kept of the part, with their days and names, or one of their ids
    /// to read what it said. Leave it out for the text as it is now.
    version: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadRoot {
    /// The work-relative root id from list_roots.
    root: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct BeginLens {
    /// The id of the next lens listed in the review prompt.
    lens: String,
}

/// What `propose_comment` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ProposeComment {
    /// The branch's identifier, as `list_branches` gives it.
    branch: String,
    /// The exact fragment of the branch's saved prose the comment is anchored to.
    quote: String,
    /// What the comment is about.
    label: CommentLabel,
    /// Required for continuidad: the contradicted root's id from query_graph or list_roots.
    root: Option<String>,
    /// Why it is said.
    rationale: String,
    /// The text that would go where the quote is, when the comment proposes one.
    #[serde(default)]
    proposal: Option<String>,
}

/// Every tool the server offers, in the order an agent sees them; none when a schema cannot be made.
pub(super) fn all(review: bool) -> Option<Vec<Tool>> {
    let mut tools = vec![
        read_tool(
            LIST_BRANCHES,
            "Use this to find the parts of the work and their identifiers. Gives the branches in tree order, each with its title, type, status, words, the day last saved, whether it is published (or approved, where the work comes out together) and the branch that holds its plan. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_BRANCH,
            "Use this to read the text of a part. Gives the saved prose of one branch, or the passage the author selected. Takes the branch identifier from list_branches. With version, what the part said before.",
            schema::<ReadBranch>()?,
        ),
        read_tool(
            READ_WHERE_WE_ARE,
            "Use this to know where the story stands in the author's own words. Gives «Dónde estamos» exactly as it is saved. Takes no arguments.",
            empty_schema(),
        ),
        story::state_tool(),
    ];
    if review {
        tools.extend(review_tools()?);
    }
    tools.push(Tool::new(
        PROPOSE_COMMENT,
        "Use this to tell the author something about an exact passage: it leaves a labelled comment on it. Quote the saved Markdown or the wording as the editor shows it. A continuidad comment requires the contradicted root's id.",
        schema::<ProposeComment>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    Some(tools)
}

/// The reads of a review, the thread, and the one thing a discussion may write: its reply.
pub(super) fn discussion_tools() -> Option<Vec<Tool>> {
    let mut tools = all(true)?;
    tools.retain(|tool| !matches!(tool.name.as_ref(), PROPOSE_COMMENT | BEGIN_LENS));
    tools.push(read_tool(
        READ_THREAD,
        "Read the comment being discussed: its quote, the whole paragraphs it is in with those around them, and every message. Takes no arguments.",
        empty_schema(),
    ));
    tools.push(
        Tool::new(
            REPLY,
            "Answer the selected thread. The optional proposal replaces only its quoted text when the author accepts it.",
            schema::<super::review::Answer>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

/// What a discussion answers itself: none for a read, which is answered as in any other run.
fn discuss(
    server: &Vivarium,
    thread: &Discussion,
    name: &str,
    arguments: &JsonObject,
) -> Option<CallToolResult> {
    Some(match name {
        READ_THREAD if arguments.is_empty() => {
            let (Some(work), Some(scope)) = (server.work_dir(), server.scope.as_ref()) else {
                return Some(refused("no work is open"));
            };
            let verse = crate::tree::is_verse(work.path(), &scope.branch);
            answer(thread.read(work, &scope.branch, verse))
        }
        REPLY => {
            if parse(arguments.clone()).is_ok_and(|reply| thread.answer(reply)) {
                answer("reply recorded")
            } else {
                refused("read the thread and send one reply with text and an optional proposal")
            }
        }
        PROPOSE_COMMENT | BEGIN_LENS => refused("that tool is not available in a discussion"),
        _ => return None,
    })
}

pub(super) fn for_chat(drafting: bool, prepare: bool) -> Option<Vec<Tool>> {
    let mut tools = all(false)?;
    tools.pop();
    tools.extend(context_tools()?);
    tools.extend(story::context_tools()?);
    tools.extend(skill_tools::definitions()?);
    tools.extend(agent_tools::definitions()?);
    if drafting {
        tools.push(draft::definition()?);
    } else {
        tools.extend(chat::definitions()?);
        tools.extend(memory_tools::offered(prepare)?);
    }
    Some(tools)
}

fn review_tools() -> Option<Vec<Tool>> {
    let mut tools = Vec::from(context_tools()?);
    tools.extend(story::context_tools()?);
    tools.extend(skill_tools::definitions()?);
    tools.extend(agent_tools::definitions()?);
    tools.push(
        Tool::new(
            BEGIN_LENS,
            "Use this before you review with a lens: it records which one is starting.",
            schema::<BeginLens>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

fn context_tools() -> Option<[Tool; 4]> {
    Some([
        read_tool(
            LIST_ROOTS,
            "Use this to find who and what the work has on file, with their ids. Gives each root with its type, aliases, status, first and last appearance and how often it appears. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_ROOT,
            "Use this to read all the work keeps about one root: its properties by name and kind, its connections, who knows it, and its text as saved Markdown. With a part open it tells what holds there and says from which part anything changes. Takes its id from list_roots.",
            schema::<ReadRoot>()?,
        ),
        graph_tools::definition()?,
        search_tools::definition()?,
    ])
}

/// The tools of a run that attributes the lines of a canon document.
pub(super) fn for_canon() -> Option<Vec<Tool>> {
    let mut tools = Vec::from(context_tools()?);
    tools.truncate(2);
    tools.extend(story::canon_tools()?);
    tools.push(
        Tool::new(
            PROPOSE_ATTRIBUTION,
            "Proposes who speaks, and to whom, on lines of the canon document that no transcript marks, each with the evidence that supports it. For the author to decide.",
            schema::<super::canon::Attributions>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

/// The tools of a run that checks who is present in some scenes: it reads the scenes, the parts and the
/// characters, and its one proposal tool queues a character in a scene for the author to decide.
pub(super) fn for_presence() -> Option<Vec<Tool>> {
    let mut tools = story::presence_tools()?;
    tools.push(read_tool(
        READ_BRANCH,
        "The saved prose of one part. Takes the branch identifier from list_scenes.",
        schema::<ReadBranch>()?,
    ));
    let [roots, ..] = context_tools()?;
    tools.push(roots);
    tools.push(
        Tool::new(
            PROPOSE_PRESENCE,
            "Proposes that a character is present in a scene where no name or alias shows it, for example because only a pronoun refers to them. Give the part, the scene's place in it from 0, the character's root id and an exact quote from that scene's saved text that shows it. A quote that is not in the scene, or a root that is not a character of the work, is refused. For the author to decide.",
            schema::<super::presence::Presence>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

const READ_REJECTIONS: &str = "read_rejections";
const PROPOSE_PREFERENCE: &str = "propose_preference";

/// The tools of the run at the close of a part that reads what she rejected: one read, one proposal.
pub(super) fn for_lessons() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            READ_REJECTIONS,
            "What the author rejected or corrected, by label: for each, the passage a suggestion was about, what was suggested and, when she gave them, her reason and the words she kept instead; and the rules she has, has waiting or declined. Takes no arguments.",
            empty_schema(),
        ),
        Tool::new(
            PROPOSE_PREFERENCE,
            "Proposes a preference of the author, with her before and after, from several rejections of one label. For her to decide; nothing enters her preferences without her.",
            schema::<super::lessons::Preference>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    ])
}

fn call_lessons(
    scope: &super::lessons::Scope,
    work: &crate::store::Directory,
    name: &str,
    arguments: JsonObject,
) -> CallToolResult {
    match name {
        READ_REJECTIONS if arguments.is_empty() => {
            let known = crate::engine::known_rules(work);
            answer(serde_json::json!({ "labels": scope.groups, "rules": known }).to_string())
        }
        PROPOSE_PREFERENCE => match parse::<super::lessons::Preference>(arguments) {
            Ok(asked) if scope.accepts(&asked) => match (scope.write)(asked) {
                Ok(()) => answer(serde_json::json!({ "status": "pending" }).to_string()),
                Err(error) => refused(error.to_string()),
            },
            _ => refused(
                "propose_preference takes a rejected label, a short rule, and a before and an after",
            ),
        },
        other => refused(format!("there is no tool called {other}")),
    }
}

pub(super) fn for_close() -> Option<Vec<Tool>> {
    let mut tools = all(true)?;
    tools.retain(|tool| !matches!(tool.name.as_ref(), PROPOSE_COMMENT | BEGIN_LENS));
    tools.push(Tool::new(
        "propose_change",
        "Use this to propose a change to a root or to where-we-are.md, for the author to decide: an exact quote of the body and what replaces it. To add something, keep the quote inside the replacement. An empty quote is allowed only when where-we-are.md is missing or empty.",
        schema::<super::close::Change>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_decision",
        "Use this when the part settles something about the plot that the author decided, never for a detail: it proposes to record what holds from now on, the version it replaces and the phrases that told that version, for her to accept.",
        schema::<super::close::DecisionProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_voice",
        "Use this when the part shows something about how the author writes: it proposes a change to their voice, quoting an exact passage, for them to decide. Toward current adds a trait of how they write today; toward ideal, which needs polish on, names a gap with the part to cut.",
        schema::<super::close::VoiceProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_plan",
        "Use this only when the part leaves a point of its plan open: it proposes a change to the plan for the author to decide, quoting an exact passage of the plan, with the question that is still open.",
        schema::<super::close::PlanProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_function",
        "Use this once for each character that moves something in the part being closed: the character, the arc it moves if any, and one sentence in Spanish, for the author to accept or edit. Call read_character_functions first.",
        schema::<super::close::FunctionProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_discovery",
        "Use this when the part being closed shows someone coming to know or suspect something a root keeps: the root, who, whether they know it or only suspect it, and the passage that shows it, for the author to accept. Call read_knowledge first.",
        schema::<super::close::DiscoveryProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(read_tool(
        "read_practice_guide",
        "Use this to know what the author is practising: reads their practice guide. Takes no arguments.",
        empty_schema(),
    ));
    tools.push(Tool::new(
        "propose_practice_entry",
        "Use this when the part shows something about what the practice guide asks: it proposes one dated entry for the author's practice log, a short note in Spanish, for them to decide.",
        schema::<super::close::PracticeProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(withdrawing()?);
    Some(tools)
}

fn withdrawing() -> Option<Tool> {
    Some(Tool::new(
        "withdraw_proposal",
        "Use this when you see that a proposal you made in this run was wrong: it takes it back, by the id it was answered with, before the author sees it. Then propose it again as it should be.",
        schema::<super::close::Withdrawal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)))
}

/// The tools of a propagation: everything a run reads, and one proposal tool for one place.
pub(super) fn for_propagation() -> Option<Vec<Tool>> {
    let mut tools = all(true)?;
    // A propagation gets no fixed layer, so none of the reads that layer speaks of.
    tools.retain(|tool| {
        !matches!(tool.name.as_ref(), PROPOSE_COMMENT | BEGIN_LENS)
            && !agent_tools::handles(tool.name.as_ref())
    });
    tools.push(Tool::new(
        "propose_change",
        "Use this once for each sentence that still tells a replaced version: path is the place's id, the quote is the exact saved sentence, and the replacement tells the new version with no retired phrase. The author decides each one.",
        schema::<super::close::Change>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(withdrawing()?);
    Some(tools)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadLegacyFile {
    /// The file's path inside the folder, as list_legacy_files gives it.
    path: String,
}

pub(super) fn for_migration() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            LIST_LEGACY_FILES,
            "The files of the author's existing folder that Vivarium reads, each with what it is: character, relationships, secrets, part, tone, skill or unrecognized. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_LEGACY_FILE,
            "The text of one Markdown file of the folder, exactly as it is saved. Takes its path from list_legacy_files.",
            schema::<ReadLegacyFile>()?,
        ),
        Tool::new(
            PROPOSE_GROUP,
            "Proposes the relationships or the secrets one file of the bible holds, for the author to decide. Quote the bible's exact words in each item.",
            schema::<super::migration::Proposal>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    ])
}

/// A tool that only reads, and says so.
pub(super) fn read_tool(
    name: &'static str,
    description: &'static str,
    input_schema: Arc<JsonObject>,
) -> Tool {
    Tool::new(name, description, input_schema)
        .with_annotations(ToolAnnotations::new().read_only(true))
}

pub(super) fn schema<T: JsonSchema + 'static>() -> Option<Arc<JsonObject>> {
    rmcp::handler::server::tool::schema_for_input::<T>().ok()
}

pub(super) fn empty_schema() -> Arc<JsonObject> {
    rmcp::handler::server::common::schema_for_empty_input()
}

/// What the tool called `name` answers with.
pub(super) fn call(server: &Vivarium, name: &str, mut arguments: JsonObject) -> CallToolResult {
    match super::named::resolve(server, name, &mut arguments) {
        Ok(()) => super::named::hinted(dispatch(server, name, arguments)),
        Err(which) => refused(which),
    }
}

fn dispatch(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    if let Some(thread) = server
        .scope
        .as_ref()
        .and_then(|scope| scope.discussion.as_ref())
        && let Some(said) = discuss(server, thread, name, &arguments)
    {
        return said;
    }
    if server.migration.is_some() {
        return call_migration(server, name, arguments);
    }
    if let Some(scope) = &server.view_marks {
        return super::view_marks::call(scope, name, arguments);
    }
    if let Some(scope) = server
        .canon
        .as_ref()
        .filter(|_| name == PROPOSE_ATTRIBUTION)
    {
        return propose_attribution(scope, arguments);
    }
    if let Some(scope) = &server.lessons {
        return call_lessons(scope, server.directory(), name, arguments);
    }
    if let Some(scope) = server
        .presence
        .as_ref()
        .filter(|_| name == PROPOSE_PRESENCE)
    {
        return propose_presence(scope, arguments);
    }
    call_shared(server, name, arguments)
}

/// The tools a work's runs share: the author's skills, memories and story reads, then the close's and
/// the review's or chat's own.
fn call_shared(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    if skill_tools::handles(name) {
        return skill_tools::call(server, name, arguments);
    }
    if agent_tools::handles(name) {
        return agent_tools::call(server, name, arguments);
    }
    if memory_tools::handles(name) {
        return memory_tools::call(server, name, arguments);
    }
    if story::handles(name) {
        return story::call(server, name, arguments);
    }
    if server.close.is_some() {
        return call_close(server, name, arguments);
    }
    call_work(server, name, arguments)
}

/// The tools of a review or a chat.
fn call_work(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    match name {
        LIST_BRANCHES => list_branches(server),
        READ_BRANCH => read_branch(server, arguments),
        READ_WHERE_WE_ARE => read_where_we_are(server),
        LIST_ROOTS => list_roots(server),
        READ_ROOT => read_root(server, arguments),
        graph_tools::QUERY_GRAPH => graph_tools::call(server, arguments),
        search_tools::SEARCH_WORK => search_tools::call(server, arguments),
        PROPOSE_COMMENT => propose_comment(server, arguments),
        BEGIN_LENS => begin_lens(server, arguments),
        other => call_chat(server, other, arguments),
    }
}

/// The tools of a chat, and of the draft it may be asked for.
fn call_chat(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    if name != draft::PROPOSE {
        return chat::call(server, name, arguments);
    }
    match server.chat() {
        Some(scope) => draft::propose(server, &scope, arguments),
        None => refused("no draft was requested"),
    }
}

fn propose_presence(scope: &super::presence::Scope, arguments: JsonObject) -> CallToolResult {
    use super::presence::Outcome;
    let Ok(asked) = parse::<super::presence::Presence>(arguments) else {
        return refused(
            "propose_presence takes a branch, a scene, a root and an evidence quote, and nothing else",
        );
    };
    if !scope.branches.contains(&asked.branch) {
        return refused(format!(
            "there is nothing to check in {}: ask only about the parts you were given",
            asked.branch
        ));
    }
    match (scope.write)(asked) {
        Ok(Outcome::Queued) => answer(serde_json::json!({ "status": "pending" }).to_string()),
        Ok(Outcome::Covered) => answer(
            serde_json::json!({ "status": "dropped", "why": "the names already show they are there" })
                .to_string(),
        ),
        Ok(Outcome::Dismissed) => answer(
            serde_json::json!({ "status": "dropped", "why": "the author already set this aside for this text" })
                .to_string(),
        ),
        Err(error) => refused(error.to_string()),
    }
}

fn propose_attribution(scope: &super::canon::Scope, arguments: JsonObject) -> CallToolResult {
    match parse::<super::canon::Attributions>(arguments) {
        Ok(asked) if !asked.attributions.is_empty() => match (scope.write)(asked.attributions) {
            Ok(count) => {
                answer(serde_json::json!({ "queued": count, "status": "pending" }).to_string())
            }
            Err(error) => refused(error.to_string()),
        },
        _ => refused(
            "propose_attribution takes attributions, each with a line, who speaks, to whom and the reason",
        ),
    }
}

fn call_migration(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let (Some(scope), Some(folder)) = (&server.migration, server.work_dir()) else {
        return refused("no folder is being brought in");
    };
    match name {
        LIST_LEGACY_FILES => {
            let files = scope
                .files
                .iter()
                .map(|(path, role)| serde_json::json!({ "path": path, "role": role }))
                .collect::<Vec<_>>();
            answer(serde_json::json!({ "folder": scope.folder, "files": files }).to_string())
        }
        READ_LEGACY_FILE => read_legacy_file(scope, folder, arguments),
        PROPOSE_GROUP => match parse::<super::migration::Proposal>(arguments) {
            Ok(proposal) => match (scope.write)(proposal) {
                Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
                Err(error) => refused(error.to_string()),
            },
            Err(_) => refused("propose_group takes a group, its source file and its items"),
        },
        other => refused(format!("there is no tool called {other}")),
    }
}

/// The text of one file the folder lists, and nothing outside the list.
fn read_legacy_file(
    scope: &super::migration::Scope,
    folder: &crate::store::Directory,
    arguments: JsonObject,
) -> CallToolResult {
    let Ok(asked) = parse::<ReadLegacyFile>(arguments) else {
        return refused("read_legacy_file takes the path of a file, and nothing else");
    };
    if !scope.files.iter().any(|(path, _)| *path == asked.path) {
        return refused(format!(
            "there is no file called {} in this folder",
            asked.path
        ));
    }
    match folder
        .read(std::path::Path::new(&asked.path))
        .map(String::from_utf8)
    {
        Ok(Ok(text)) => answer(text),
        Ok(Err(_)) => refused("that file is not text"),
        Err(error) => refused(format!("the file cannot be read: {error}")),
    }
}

fn call_close(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    match name {
        LIST_BRANCHES => list_branches(server),
        READ_BRANCH => read_branch(server, arguments),
        READ_WHERE_WE_ARE => read_where_we_are(server),
        LIST_ROOTS => list_roots(server),
        READ_ROOT => read_root(server, arguments),
        graph_tools::QUERY_GRAPH => graph_tools::call(server, arguments),
        search_tools::SEARCH_WORK => search_tools::call(server, arguments),
        "propose_change" => propose_change(server, arguments),
        "propose_voice" => propose_voice(server, arguments),
        other => call_close_plan(server, other, arguments),
    }
}

/// The close's tools for the episode plan and the practice log.
fn call_close_plan(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    match name {
        "propose_plan" => propose_plan(server, arguments),
        "propose_decision" => propose_decision(server, arguments),
        "propose_function" => propose_function(server, arguments),
        "propose_discovery" => propose_discovery(server, arguments),
        "read_practice_guide" => read_practice_guide(server),
        "propose_practice_entry" => propose_practice_entry(server, arguments),
        "withdraw_proposal" => withdraw_proposal(server, arguments),
        other => refused(format!("there is no tool called {other}")),
    }
}

fn propose_change(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(scope), Some(work), Ok(mut change)) = (
        &server.close,
        server.work_dir(),
        parse::<super::close::Change>(arguments),
    ) else {
        return refused(
            "propose_change needs an active close, a path, an exact quote and a replacement",
        );
    };
    if !server.propagating {
        let check = faults::decided(work, &server.kit).added(&change.quote, &change.replacement);
        match server
            .asked()
            .judge(&change.path, &change.replacement, &check)
        {
            Ok(warning) => change.note = warning,
            Err(why) => return refused(why),
        }
    }
    match (scope.write)(work, change) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn propose_decision(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(scope), Some(work), Ok(change)) = (
        &server.close,
        server.work_dir(),
        parse::<super::close::DecisionProposal>(arguments),
    ) else {
        return refused(
            "propose_decision needs an active close, a title, what holds now, what it replaced and its retired phrases",
        );
    };
    match (scope.decision)(work, change) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn propose_plan(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(Some((_, write))), Some(work), Ok(change)) = (
        server.close.as_ref().map(|scope| scope.plan.as_ref()),
        server.work_dir(),
        parse::<super::close::PlanProposal>(arguments),
    ) else {
        return refused(
            "propose_plan needs this part's plan, an exact quote, a replacement and a question",
        );
    };
    match write(work, change) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn read_practice_guide(server: &Vivarium) -> CallToolResult {
    let (Some(Some((read, _))), Some(work)) = (
        server.close.as_ref().map(|scope| scope.practice.as_ref()),
        server.work_dir(),
    ) else {
        return refused("read_practice_guide needs an active close with a practice guide");
    };
    match read(work) {
        Ok(text) => answer(text),
        Err(error) => refused(error.to_string()),
    }
}

fn propose_function(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(scope), Some(work), Ok(change)) = (
        &server.close,
        server.work_dir(),
        parse::<super::close::FunctionProposal>(arguments),
    ) else {
        return refused("propose_function needs an active close, a character and what it moves");
    };
    match (scope.function)(work, change) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn propose_discovery(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(scope), Some(work), Ok(change)) = (
        &server.close,
        server.work_dir(),
        parse::<super::close::DiscoveryProposal>(arguments),
    ) else {
        return refused("propose_discovery needs an active close, a root, who and a quote");
    };
    match (scope.discovery)(work, change) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn withdraw_proposal(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(scope), Some(work), Ok(asked)) = (
        &server.close,
        server.work_dir(),
        parse::<super::close::Withdrawal>(arguments),
    ) else {
        return refused("withdraw_proposal takes the id a proposal was answered with");
    };
    match (scope.withdraw)(work, asked) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "withdrawn" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn propose_practice_entry(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(Some((_, write))), Some(work), Ok(change)) = (
        server.close.as_ref().map(|scope| scope.practice.as_ref()),
        server.work_dir(),
        parse::<super::close::PracticeProposal>(arguments),
    ) else {
        return refused("propose_practice_entry needs an active close and a short entry");
    };
    match write(work, change) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn propose_voice(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let (Some(scope), Some(work), Ok(change)) = (
        &server.close,
        server.work_dir(),
        parse::<super::close::VoiceProposal>(arguments),
    ) else {
        return refused(
            "propose_voice needs an active close, a text and an exact quote of the part",
        );
    };
    match (scope.voice)(work, change) {
        Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
        Err(error) => refused(error.to_string()),
    }
}

fn list_branches(server: &Vivarium) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let listing = story::branches_listing(work, &server.kit, &server.work, &(server.now)());
    if !work.is_current() {
        return refused("the open work has moved");
    }
    answer(listing.to_string())
}

fn read_branch(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<ReadBranch>(arguments) else {
        return refused("read_branch takes the identifier of a branch and optionally a version");
    };
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    // An earlier version is never the part as it is, so it does not count as having read it.
    if let Some(version) = asked.version.as_deref() {
        return super::version_reads::read(server, work, &asked.branch, version);
    }
    // A save moves the file aside for the time it takes to read it: a read that meets that moment is
    // tried once more before it is refused.
    let read = readable_source(server, work, &asked.branch).or_else(|_| {
        before_reading_again();
        readable_source(server, work, &asked.branch)
    });
    match read {
        Ok(source) => {
            if server.chat().is_some() {
                let name = tree::scan_open(work, &server.kit)
                    .into_iter()
                    .find(|node| node.id == asked.branch)
                    .map_or_else(|| asked.branch.clone(), |node| node.label);
                server.note([name]);
            }
            server.note_file(&asked.branch, &source);
            branch_passage(server, &asked.branch, source)
        }
        Err(refusal) => refusal,
    }
}

/// How long a read of a branch waits before it is tried once more.
const READ_AGAIN_AFTER: std::time::Duration = std::time::Duration::from_millis(40);

/// The source of a branch the run may read, or the refusal the model is told.
fn readable_source(
    server: &Vivarium,
    work: &crate::store::Directory,
    branch: &str,
) -> Result<String, CallToolResult> {
    if !can_read(server, work, branch) {
        return Err(refused(match server.branch_file(work, branch) {
            Some(_) => format!(
                "the branch cannot be read in this run, which reads what it is about and what is already published: {branch}"
            ),
            None => format!("there is no branch called {branch} in this work"),
        }));
    }
    branch_source(work, branch)
        .map_err(|error| refused(format!("the branch cannot be read: {error}")))
}

#[cfg(not(test))]
fn before_reading_again() {
    std::thread::sleep(READ_AGAIN_AFTER);
}

#[cfg(test)]
thread_local! {
    /// What a test does in the moment before a refused read of a branch is tried again.
    static BEFORE_READING_AGAIN: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}

/// Lets a test act in the moment before a refused read of a branch is tried again.
#[cfg(test)]
pub(crate) fn on_reading_again(act: impl FnOnce() + 'static) {
    BEFORE_READING_AGAIN.with(|held| *held.borrow_mut() = Some(Box::new(act)));
}

#[cfg(test)]
fn before_reading_again() {
    let _ = READ_AGAIN_AFTER;
    if let Some(act) = BEFORE_READING_AGAIN.with(|held| held.borrow_mut().take()) {
        act();
    }
}

/// Whether the run may read the branch: the one it is about, and for a review also what is already
/// published, since that is established fact.
pub(super) fn can_read(server: &Vivarium, work: &crate::store::Directory, branch: &str) -> bool {
    can_read_if(
        server,
        branch,
        || server.branch_file(work, branch).is_some(),
        || {
            tree::scan_open(work, &server.kit)
                .iter()
                .any(|node| node.id == branch && node.firm)
        },
    )
}

/// `can_read` for a branch of a tree already read, so that looking through a whole work does not
/// read it once more for each of its branches.
pub(super) fn can_read_node(server: &Vivarium, node: &tree::Node) -> bool {
    can_read_if(server, &node.id, || true, || node.firm)
}

fn can_read_if(
    server: &Vivarium,
    branch: &str,
    exists: impl FnOnce() -> bool,
    published: impl FnOnce() -> bool,
) -> bool {
    if server
        .presence
        .as_ref()
        .is_some_and(|scope| !scope.branches.iter().any(|allowed| allowed == branch))
    {
        return false;
    }
    if server.close.as_ref().is_some_and(|scope| {
        scope.branch != branch
            && scope.plan.as_ref().is_none_or(|(plan, _)| plan != branch)
            && !scope.readable.iter().any(|readable| readable == branch)
    }) {
        // What is published stands: a close and a propagation look it up instead of remembering it.
        return published();
    }
    if server
        .scope
        .as_ref()
        .is_none_or(|scope| scope.permits(branch))
    {
        return exists();
    }
    server.scope.is_some() && published()
}

fn branch_source(work: &crate::store::Directory, branch: &str) -> std::io::Result<String> {
    let bytes = work.read(std::path::Path::new(branch))?;
    if !work.is_current() {
        return Err(std::io::Error::other("the open work has moved"));
    }
    String::from_utf8(bytes).map_err(std::io::Error::other)
}

/// The text of a part as a model reads it: its header image, when it has one, said in brackets at the top.
fn with_cover_line(source: &str, text: &str) -> String {
    match vivarium_core::cover_stand_in(source) {
        Some(line) => format!("{line}\n\n{text}"),
        None => text.to_owned(),
    }
}

fn branch_passage(server: &Vivarium, branch: &str, source: String) -> CallToolResult {
    let Some(scope) = server.scope.as_ref().filter(|scope| scope.branch == branch) else {
        let body = vivarium_core::with_media_stand_ins(split(&source).body);
        return answer(with_cover_line(&source, &body));
    };
    let verse = server
        .work_dir()
        .is_some_and(|work| crate::tree::is_verse(work.path(), branch));
    let cover = vivarium_core::cover_stand_in(&source);
    match scope
        .passage(source, verse)
        .map(|passage| vivarium_core::with_media_stand_ins(&passage))
    {
        Ok(passage) => answer(match cover {
            Some(line) => format!("{line}\n\n{passage}"),
            None => passage,
        }),
        Err(error) => refused(error.to_string()),
    }
}

fn list_roots(server: &Vivarium) -> CallToolResult {
    match story::Ctx::new(server) {
        Ok(ctx) => answer(story::roots_listing(&ctx).to_string()),
        Err(refusal) => refusal,
    }
}

fn read_root(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<ReadRoot>(arguments) else {
        return refused("read_root takes a root id");
    };
    let unread = || refused("that root cannot be read in this work");
    let Some(work) = server.work_dir() else {
        return unread();
    };
    match roots::agent_read(work, &asked.root) {
        Some((_, source))
            if roots::withheld(&source) || roots::kept_from_team(work, &asked.root) =>
        {
            refused(format!(
                "the author set {} to never go to the team, so it is not read",
                asked.root
            ))
        }
        Some((id, source)) => {
            server.note_file(&asked.root, &source);
            let title = vivarium_core::field(split(&source).front, "title");
            server.note([title.unwrap_or_else(|| asked.root.clone())]);
            let told = roots::for_the_model(&roots::for_the_team(work, &id, &source));
            let at = super::story::run_branch(server);
            answer(roots::Pages::read(work, &server.kit, at).page(&id, &told))
        }
        None => unread(),
    }
}

fn begin_lens(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<BeginLens>(arguments) else {
        return refused("begin_lens takes a review lens");
    };
    if server
        .scope
        .as_ref()
        .is_some_and(|scope| scope.begin_lens(&asked.lens))
    {
        answer("lens recorded")
    } else {
        refused("that lens is not next in this review")
    }
}

fn read_where_we_are(server: &Vivarium) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("the open work has moved");
    };
    match roots::where_we_are_prose(work) {
        Some(prose) => {
            server.note(["Dónde estamos".to_owned()]);
            answer(prose)
        }
        // A work that has none yet is a fact, not a failure: an error here would end the whole run.
        None => answer("This work has no «Dónde estamos» yet."),
    }
}

fn propose_comment(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(mut asked) = parse::<ProposeComment>(arguments) else {
        return refused(
            "propose_comment takes a branch, the exact quote, a label, a rationale, an optional proposal and a root id required for continuidad",
        );
    };
    if forbids_label(server, asked.label) {
        return refused("that comment label is not allowed by the active lens");
    }
    let (work, file) = match comment_target(server, &asked.branch) {
        Ok(target) => target,
        Err(refusal) => return refusal,
    };
    if let Err(message) = validate_comment_root(work, &asked) {
        return refused(message);
    }
    let note = match check_comment(server, work, &mut asked) {
        Ok(note) => note,
        Err(refusal) => return refusal,
    };
    if let Some(scope) = &server.scope
        && let Some(revision) = &scope.consistency_revision
    {
        return queue_consistency(work, scope, revision, asked);
    }
    if already_said(server, work, &file, &asked.quote) {
        return answer("that quote already has a comment; go on with the next one");
    }
    let at = (server.now)();
    let proposal = as_proposal(
        &asked,
        server.scope.as_deref(),
        server.scope.as_ref().and_then(|scope| scope.selection()),
        None,
        &at,
    );
    match (server.write)(work, &file, &[proposal], server.scope.as_deref()) {
        Ok(comments) => left(server, asked.branch, comments, &note),
        Err(error) => not_kept(server, &error),
    }
}

/// Tells the app of the comment that was kept, and the agent its id with what is worth a look in it.
fn left(
    server: &Vivarium,
    branch: String,
    comments: Vec<crate::comments::Comment>,
    note: &faults::Check,
) -> CallToolResult {
    let Some(comment) = comments.into_iter().next() else {
        return refused("the comment was not saved");
    };
    if let Some(scope) = &server.scope {
        scope.found(&comment.id);
    }
    let kept = serde_json::json!({ "id": comment.id, "status": comment.status });
    emit_comment(server, branch, comment);
    answer(faults::noted(&kept.to_string(), note))
}

/// A quote that is not there is the agent's to correct; a file that cannot be written is not.
fn not_kept(server: &Vivarium, error: &crate::EngineError) -> CallToolResult {
    if matches!(
        error,
        crate::EngineError::Io(_) | crate::EngineError::SaveFailed(_)
    ) {
        server.broke();
    }
    refused(error.to_string())
}

/// Holds a comment whose suggested text adds what the author ruled out, or warns her in its rationale;
/// what is left for the agent to weigh comes back.
fn check_comment(
    server: &Vivarium,
    work: &crate::store::Directory,
    asked: &mut ProposeComment,
) -> Result<faults::Check, CallToolResult> {
    let Some(replacement) = asked.proposal.as_deref() else {
        return Ok(faults::Check::default());
    };
    let verse = crate::tree::is_verse(work.path(), &asked.branch);
    let whole = branch_source(work, &asked.branch).ok().and_then(|source| {
        let next = faults::spliced(&source, verse, &asked.quote, replacement)?;
        Some((source, next))
    });
    let check = match &whole {
        Some((before, after)) => faults::prose(work, &server.kit).added(before, after),
        // A quote that is nowhere is refused further on; its words alone can still be checked.
        None => faults::decided(work, &server.kit).added(&asked.quote, replacement),
    };
    let warning = server
        .asked()
        .judge(&asked.branch, replacement, &check)
        .map_err(refused)?;
    asked.rationale = faults::warned(&asked.rationale, warning);
    Ok(check)
}

/// The work and the branch file a comment is for, or what to tell the agent.
fn comment_target<'a>(
    server: &'a Vivarium,
    branch: &str,
) -> Result<(&'a crate::store::Directory, std::path::PathBuf), CallToolResult> {
    let work = server
        .work_dir()
        .ok_or_else(|| refused("no work is open"))?;
    let file = server
        .branch_file(work, branch)
        .ok_or_else(|| refused(format!("there is no branch called {branch} in this work")))?;
    Ok((work, file))
}

/// Whether the active lens of a review does not allow the label.
fn forbids_label(server: &Vivarium, label: CommentLabel) -> bool {
    server
        .scope
        .as_ref()
        .is_some_and(|scope| !scope.permits_label(label))
}

/// Whether the quote already has a comment and the run does not add another: one that carries on from a stopped run, or the
/// second reading, which counts what an open comment already says as found and leaves alone what the author decided in an
/// earlier second reading.
fn already_said(
    server: &Vivarium,
    work: &crate::store::Directory,
    file: &std::path::Path,
    quote: &str,
) -> bool {
    let Some(scope) = server
        .scope
        .as_ref()
        .filter(|scope| scope.skips_commented() || scope.is_second_reading())
    else {
        return false;
    };
    let mut said = crate::comments::said_of(work, file, quote);
    if scope.is_second_reading() {
        said.retain(|comment| comment.open || comment.second_reading);
    }
    for comment in said.iter().filter(|comment| comment.open) {
        scope.found(&comment.id);
    }
    !said.is_empty()
}

fn queue_consistency(
    work: &crate::store::Directory,
    scope: &super::review::Scope,
    revision: &str,
    asked: ProposeComment,
) -> CallToolResult {
    if asked.label != CommentLabel::Continuidad || !scope.permits(&asked.branch) {
        return refused("consistency only accepts continuity comments on the checked branch");
    }
    let verse = crate::tree::is_verse(work.path(), &asked.branch);
    let valid = branch_source(work, &asked.branch).is_ok_and(|source| {
        crate::comments::check_consistency_quote(source, verse, revision, &asked.quote)
    });
    if !valid {
        return refused(
            "the quote could not be located in the checked prose; propose it again with an exact, unambiguous quote",
        );
    }
    if scope.queue(asked) {
        answer("Finding held until the integrity audit passes")
    } else {
        refused("read the checked branch with read_branch before proposing a finding")
    }
}

pub(super) fn keep_consistency(server: &Vivarium, scope: &super::review::Scope) -> bool {
    let pending = scope.take_pending();
    if pending.is_empty() {
        return true;
    }
    let work = server.directory();
    let Some(file) = server.branch_file(work, &scope.branch) else {
        return false;
    };
    let at = (server.now)();
    // One comment for each quote and root, whether it was said twice in this reading or in one before.
    let mut said = std::collections::HashSet::new();
    let proposals = pending
        .iter()
        .filter(|asked| {
            said.insert((asked.quote.as_str(), asked.root.as_deref()))
                && !has_finding((work, &file), scope, asked)
        })
        .map(|asked| {
            as_proposal(
                asked,
                Some(scope),
                None,
                scope.consistency_revision.as_deref(),
                &at,
            )
        })
        .collect::<Vec<_>>();
    let Ok(comments) = (server.write)(work, &file, &proposals, Some(scope)) else {
        return false;
    };
    for comment in comments {
        scope.found(&comment.id);
        emit_comment(server, scope.branch.clone(), comment);
    }
    true
}

/// Whether the branch already has a comment, open or decided, on this quote against this root: reading the same text again
/// does not say the same contradiction twice.
fn has_finding(
    (work, file): (&crate::store::Directory, &std::path::Path),
    scope: &super::review::Scope,
    asked: &ProposeComment,
) -> bool {
    let mut said = crate::comments::said_of(work, file, &asked.quote);
    said.retain(|comment| comment.root == asked.root);
    for comment in said.iter().filter(|comment| comment.open) {
        scope.found(&comment.id);
    }
    !said.is_empty()
}

fn as_proposal<'a>(
    asked: &'a ProposeComment,
    scope: Option<&super::review::Scope>,
    selection: Option<(&'a str, &'a [vivarium_core::CommentSpan])>,
    checked_revision: Option<&'a str>,
    at: &'a str,
) -> Proposal<'a> {
    Proposal {
        quote: &asked.quote,
        label: Some(asked.label),
        root: asked.root.as_deref(),
        selection,
        checked_revision,
        rationale: &asked.rationale,
        proposal: asked.proposal.as_deref(),
        model: scope.and_then(super::review::Scope::model),
        second_reading: scope.is_some_and(super::review::Scope::is_second_reading),
        at,
    }
}

fn emit_comment(server: &Vivarium, branch_id: String, comment: crate::comments::Comment) {
    let created = CommentCreated {
        work_id: server.work.clone(),
        branch_id,
        comment,
    };
    let _ = server
        .events
        .send(EngineEvent::CommentCreated(Box::new(created)));
}

fn validate_comment_root(
    work: &crate::store::Directory,
    asked: &ProposeComment,
) -> Result<(), &'static str> {
    match (asked.label, asked.root.as_deref()) {
        (CommentLabel::Continuidad, Some(id))
            if roots::root_sources(work).iter().any(|root| root.id == id) =>
        {
            Ok(())
        }
        (CommentLabel::Continuidad, _) => {
            Err("continuidad requires a contradicted root of this work")
        }
        (_, Some(_)) => Err("only a continuidad comment can name a contradicted root"),
        (_, None) => Ok(()),
    }
}

/// The arguments of a tool call, as the tool's own type; none when they are not what it takes.
pub(super) fn parse<T: for<'de> Deserialize<'de>>(
    arguments: JsonObject,
) -> Result<T, serde_json::Error> {
    serde_json::from_value(serde_json::Value::Object(arguments))
}

/// What a tool answers with when it worked.
///
/// Her files' text reaches a model through one rule (`roots::words_in_an_answer`): a picture, sound or
/// film reads as a word between brackets («[imagen: Nora en la ventana]») wherever it is, in a root's
/// header or on a line of a body, even inside a JSON string. Media are never sent to a model, only what
/// the author wrote beside them.
/// What holds where the run is working; a run on no branch reads every value.
pub(super) fn at_run_branch(
    server: &Vivarium,
    work: &crate::store::Directory,
    id: &str,
    file: &str,
) -> String {
    match super::story::run_branch(server) {
        Some(branch) => roots::as_of(work, &server.kit, id, file, &branch),
        None => file.to_owned(),
    }
}

pub(super) fn answer(text: impl Into<String>) -> CallToolResult {
    let text = roots::words_in_an_answer(&text.into());
    CallToolResult::success(vec![ContentBlock::text(text)])
}

/// What a tool answers with when it did not: a message the agent can read, and no error of the
/// protocol, which would hide it.
pub(super) fn refused(why: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(why.into())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_reads_media_as_the_words_beside_them() {
        let result =
            answer("Nora.\n\n![Nora en la ventana](a.assets/p.jpg)\n\n[Su voz](a.assets/v.m4a)\n");
        let text: String = result
            .content
            .iter()
            .filter_map(|block| match block {
                ContentBlock::Text(text) => Some(text.text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            text,
            "Nora.\n\n[imagen: Nora en la ventana]\n\n[audio: Su voz]\n"
        );
        assert!(!text.contains("assets"));
    }

    #[test]
    fn the_allowlist_is_four_reads_and_one_comment() {
        let tools = all(false).unwrap_or_default();
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        assert_eq!(
            names,
            [
                LIST_BRANCHES,
                READ_BRANCH,
                READ_WHERE_WE_ARE,
                story::READ_STORY_STATE,
                PROPOSE_COMMENT
            ]
        );
        for tool in &tools[..4] {
            let read_only = tool
                .annotations
                .as_ref()
                .and_then(|notes| notes.read_only_hint);
            assert_eq!(
                read_only,
                Some(true),
                "{} does not say it only reads",
                tool.name
            );
        }
        let proposal = tools[4]
            .annotations
            .as_ref()
            .and_then(|notes| notes.read_only_hint);
        assert_ne!(proposal, Some(true), "propose_comment is not a read");
    }

    const REVIEW_TOOLS: &[&str] = &[
        LIST_BRANCHES,
        READ_BRANCH,
        READ_WHERE_WE_ARE,
        story::READ_STORY_STATE,
        LIST_ROOTS,
        READ_ROOT,
        graph_tools::QUERY_GRAPH,
        search_tools::SEARCH_WORK,
        story::READ_VOICE,
        "read_work_document",
        "read_knowledge",
        "read_decisions",
        "read_notebook",
        "read_craft_metrics",
        "read_timeline",
        "read_tree",
        "read_discoveries",
        "read_comments",
        "read_marks",
        "list_scenes",
        "read_scene",
        "read_style",
        "read_preferences",
        "search_canon",
        "read_canon",
        "read_scene_checks",
        "read_task_context",
        "read_character_functions",
        "read_setups",
        skill_tools::LIST_SKILLS,
        skill_tools::READ_SKILL,
        agent_tools::READ_MEMORY,
        agent_tools::SEARCH_MEMORY,
        agent_tools::SEARCH_CONVERSATIONS,
        BEGIN_LENS,
        PROPOSE_COMMENT,
    ];

    #[test]
    fn review_4_adds_read_only_roots_and_lens_progress() {
        let tools = all(true).unwrap_or_default();
        let names = tools
            .iter()
            .map(|tool| tool.name.as_ref())
            .collect::<Vec<_>>();
        assert_eq!(names, REVIEW_TOOLS);
        for tool in &tools[3..tools.len() - 2] {
            assert_eq!(
                tool.annotations
                    .as_ref()
                    .and_then(|notes| notes.read_only_hint),
                Some(true)
            );
        }
    }

    /// E165: no read offered to the team speaks of dialogue.
    #[test]
    fn e165_no_tool_speaks_of_dialogue() {
        let tools = all(true).unwrap_or_default();
        let said = serde_json::to_string(&tools).unwrap_or_default();
        assert!(!said.to_lowercase().contains("dialogue"), "{said}");
    }

    /// agent-run-layer-2: the runs that get the fixed layer get the reads it speaks of, and only reads.
    #[test]
    fn a_review_and_a_close_read_what_the_team_keeps_and_neither_writes_it() {
        let reads = [
            agent_tools::READ_MEMORY,
            agent_tools::SEARCH_MEMORY,
            agent_tools::SEARCH_CONVERSATIONS,
        ];
        for (run, list) in [("review", all(true)), ("close", for_close())] {
            let tools = list.unwrap_or_default();
            for read in reads {
                let found = tools.iter().find(|tool| tool.name == read);
                assert_eq!(
                    found
                        .and_then(|tool| tool.annotations.as_ref())
                        .and_then(|notes| notes.read_only_hint),
                    Some(true),
                    "{run}: {read} only reads"
                );
            }
            for write in [
                memory_tools::PROPOSE_MEMORY,
                memory_tools::PROPOSE_SKILL,
                memory_tools::READ_AUTHOR_NOTES,
            ] {
                assert!(
                    !tools.iter().any(|tool| tool.name == write),
                    "{run} does not offer {write}"
                );
            }
        }
    }

    #[test]
    fn a_propagation_gets_no_fixed_layer_and_so_no_reads_of_it() {
        assert!(
            !for_propagation()
                .unwrap_or_default()
                .iter()
                .any(|tool| agent_tools::handles(&tool.name))
        );
    }

    #[test]
    fn a_discussion_reads_what_a_review_reads_and_writes_only_its_reply() {
        let discussion = discussion_tools().unwrap_or_default();
        let review = all(true).unwrap_or_default();
        let writes = |tool: &&Tool| {
            tool.annotations
                .as_ref()
                .and_then(|notes| notes.read_only_hint)
                != Some(true)
        };
        let written: Vec<_> = discussion
            .iter()
            .filter(writes)
            .map(|tool| tool.name.as_ref())
            .collect();
        assert_eq!(written, [REPLY]);
        for tool in review.iter().filter(|tool| !writes(tool)) {
            assert!(
                discussion.iter().any(|one| one.name == tool.name),
                "{}",
                tool.name
            );
        }
    }

    #[test]
    fn the_arguments_of_a_comment_are_the_ones_the_schema_names() {
        let tools = all(false).unwrap_or_default();
        let schema = tools[4].schema_as_json_value();
        assert_eq!(
            schema["required"],
            serde_json::json!(["branch", "quote", "label", "rationale"])
        );
        assert!(schema["properties"]["label"].is_object());
        let mut arguments = serde_json::json!({
            "branch": "branches/part-2.md",
            "quote": "la campana",
            "label": "norma",
            "rationale": "porque sí",
            "proposal": "la campana"
        });
        assert!(
            parse::<ProposeComment>(arguments.as_object().cloned().unwrap_or_default()).is_ok()
        );
        let mut missing = arguments.as_object().cloned().unwrap_or_default();
        missing.remove("label");
        assert!(parse::<ProposeComment>(missing).is_err());
        arguments["label"] = serde_json::json!("another label");
        assert!(
            parse::<ProposeComment>(arguments.as_object().cloned().unwrap_or_default()).is_err()
        );
        let unknown = serde_json::json!({ "branch": "b", "quote": "q", "rationale": "r", "path": "/etc/passwd" });
        assert!(parse::<ProposeComment>(unknown.as_object().cloned().unwrap_or_default()).is_err());
    }
}
