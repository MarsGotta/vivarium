//! The tools each kind of run is offered: the allowlist.

use std::sync::Arc;

use rmcp::model::{JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;

use super::commenting::ProposeComment;
use super::errands::ReadLegacyFile;
use super::reads::{BeginLens, ReadBranch, ReadRoot};
use super::{
    BEGIN_LENS, LIST_BRANCHES, LIST_LEGACY_FILES, LIST_ROOTS, PROPOSE_ATTRIBUTION, PROPOSE_COMMENT,
    PROPOSE_GROUP, PROPOSE_PREFERENCE, PROPOSE_PRESENCE, READ_BRANCH, READ_LEGACY_FILE,
    READ_REJECTIONS, READ_ROOT, READ_THREAD, READ_WHERE_WE_ARE, REPLY,
};
use crate::notebook::decisions::DecisionProposal;
use crate::team::tools::{
    graph_tools, memory_reads, memory_tools, search_tools, skill_tools, story,
};
use crate::team::{chat, closing, drafts, proposals, review, runs};

/// Every tool the server offers, in the order an assistant sees them; none when a schema cannot be made.
pub(crate) fn all(review: bool) -> Option<Vec<Tool>> {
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
pub(crate) fn discussion_tools() -> Option<Vec<Tool>> {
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
            schema::<review::Answer>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

pub(crate) fn for_chat(drafting: bool, prepare: bool) -> Option<Vec<Tool>> {
    let mut tools = all(false)?;
    tools.pop();
    tools.extend(context_tools()?);
    tools.extend(story::context_tools()?);
    tools.extend(skill_tools::definitions()?);
    tools.extend(memory_reads::definitions()?);
    if drafting {
        tools.push(drafts::definition()?);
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
    tools.extend(memory_reads::definitions()?);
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
pub(crate) fn for_canon() -> Option<Vec<Tool>> {
    let mut tools = Vec::from(context_tools()?);
    tools.truncate(2);
    tools.extend(story::canon_tools()?);
    tools.push(
        Tool::new(
            PROPOSE_ATTRIBUTION,
            "Proposes who speaks, and to whom, on lines of the canon document that no transcript marks, each with the evidence that supports it. For the author to decide.",
            schema::<proposals::Attributions>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

/// The tools of a run that checks who is present in some scenes: it reads the scenes, the parts and the
/// characters, and its one proposal tool queues a character in a scene for the author to decide.
pub(crate) fn for_presence() -> Option<Vec<Tool>> {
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
            schema::<proposals::Presence>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

/// The tools of the run at the close of a part that reads what she rejected: one read, one proposal.
pub(crate) fn for_lessons() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            READ_REJECTIONS,
            "What the author rejected or corrected, by label: for each, the passage a suggestion was about, what was suggested and, when she gave them, her reason and the words she kept instead; and the rules she has, has waiting or declined. Takes no arguments.",
            empty_schema(),
        ),
        Tool::new(
            PROPOSE_PREFERENCE,
            "Proposes a preference of the author, with her before and after, from several rejections of one label. For her to decide; nothing enters her preferences without her.",
            schema::<runs::Preference>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    ])
}

pub(crate) fn for_close() -> Option<Vec<Tool>> {
    let mut tools = all(true)?;
    tools.retain(|tool| !matches!(tool.name.as_ref(), PROPOSE_COMMENT | BEGIN_LENS));
    tools.push(Tool::new(
        "propose_change",
        "Use this to propose a change to a root or to where-we-are.md, for the author to decide: an exact quote of the body and what replaces it. To add something, keep the quote inside the replacement. An empty quote is allowed only when where-we-are.md is missing or empty.",
        schema::<closing::CloseChange>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_decision",
        "Use this when the part settles something about the plot that the author decided, never for a detail: it proposes to record what holds from now on, the version it replaces and the phrases that told that version, for her to accept.",
        schema::<DecisionProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_voice",
        "Use this when the part shows something about how the author writes: it proposes a change to their voice, quoting an exact passage, for them to decide. Toward current adds a trait of how they write today; toward ideal, which needs polish on, names a gap with the part to cut.",
        schema::<closing::VoiceProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_plan",
        "Use this only when the part leaves a point of its plan open: it proposes a change to the plan for the author to decide, quoting an exact passage of the plan, with the question that is still open.",
        schema::<closing::PlanProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_function",
        "Use this once for each character that moves something in the part being closed: the character, the arc it moves if any, and one sentence in Spanish, for the author to accept or edit. Call read_character_functions first.",
        schema::<closing::FunctionProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(Tool::new(
        "propose_discovery",
        "Use this when the part being closed shows someone coming to know or suspect something a root keeps: the root, who, whether they know it or only suspect it, and the passage that shows it, for the author to accept. Call read_knowledge first.",
        schema::<closing::DiscoveryProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(read_tool(
        "read_practice_guide",
        "Use this to know what the author is practising: reads their practice guide. Takes no arguments.",
        empty_schema(),
    ));
    tools.push(Tool::new(
        "propose_practice_entry",
        "Use this when the part shows something about what the practice guide asks: it proposes one dated entry for the author's practice log, a short note in Spanish, for them to decide.",
        schema::<closing::PracticeProposal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(withdrawing()?);
    Some(tools)
}

fn withdrawing() -> Option<Tool> {
    Some(Tool::new(
        "withdraw_proposal",
        "Use this when you see that a proposal you made in this run was wrong: it takes it back, by the id it was answered with, before the author sees it. Then propose it again as it should be.",
        schema::<closing::Withdrawal>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)))
}

/// The tools of a propagation: everything a run reads, and one proposal tool for one place.
pub(crate) fn for_propagation() -> Option<Vec<Tool>> {
    let mut tools = all(true)?;
    // A propagation gets no fixed layer, so none of the reads that layer speaks of.
    tools.retain(|tool| {
        !matches!(tool.name.as_ref(), PROPOSE_COMMENT | BEGIN_LENS)
            && !memory_reads::handles(tool.name.as_ref())
    });
    tools.push(Tool::new(
        "propose_change",
        "Use this once for each sentence that still tells a replaced version: path is the place's id, the quote is the exact saved sentence, and the replacement tells the new version with no retired phrase. The author decides each one.",
        schema::<closing::CloseChange>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    tools.push(withdrawing()?);
    Some(tools)
}

pub(crate) fn for_migration() -> Option<Vec<Tool>> {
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
            schema::<proposals::MigrationProposal>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    ])
}

/// A tool that only reads, and says so.
pub(crate) fn read_tool(
    name: &'static str,
    description: &'static str,
    input_schema: Arc<JsonObject>,
) -> Tool {
    Tool::new(name, description, input_schema)
        .with_annotations(ToolAnnotations::new().read_only(true))
}

pub(crate) fn schema<T: JsonSchema + 'static>() -> Option<Arc<JsonObject>> {
    rmcp::handler::server::tool::schema_for_input::<T>().ok()
}

pub(crate) fn empty_schema() -> Arc<JsonObject> {
    rmcp::handler::server::common::schema_for_empty_input()
}

#[cfg(test)]
mod tests {
    use super::*;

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
                crate::team::tools::story::READ_STORY_STATE,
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
        crate::team::tools::story::READ_STORY_STATE,
        LIST_ROOTS,
        READ_ROOT,
        crate::team::tools::graph_tools::QUERY_GRAPH,
        crate::team::tools::search_tools::SEARCH_WORK,
        crate::team::tools::story::READ_VOICE,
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
        crate::team::tools::skill_tools::LIST_SKILLS,
        crate::team::tools::skill_tools::READ_SKILL,
        crate::team::tools::memory_reads::READ_MEMORY,
        crate::team::tools::memory_reads::SEARCH_MEMORY,
        crate::team::tools::memory_reads::SEARCH_CONVERSATIONS,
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
            crate::team::tools::memory_reads::READ_MEMORY,
            crate::team::tools::memory_reads::SEARCH_MEMORY,
            crate::team::tools::memory_reads::SEARCH_CONVERSATIONS,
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
                crate::team::tools::memory_tools::PROPOSE_MEMORY,
                crate::team::tools::memory_tools::PROPOSE_SKILL,
                crate::team::tools::memory_tools::READ_AUTHOR_NOTES,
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
                .any(|tool| crate::team::tools::memory_reads::handles(&tool.name))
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
}
