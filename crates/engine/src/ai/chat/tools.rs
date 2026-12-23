//! Chat-only reads and proposals. Tool calls can stage a suggestion but cannot save a file.

use std::path::Path;

use rmcp::model::{CallToolResult, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::Deserialize;
use vivarium_core::{CommentProse, Document, markdown_prose, split};

use super::{ChatAnchor, Scope, decision, documents, run::ProseProposal};
use crate::ai::close::DecisionProposal;
use crate::ai::tools::{answer, empty_schema, parse, read_tool, refused, schema};
use crate::ai::{Vivarium, faults};
use crate::{roots, store};

const READ_OUTLINE: &str = "read_outline";
const PROPOSE_DOCUMENT: &str = "propose_document";
const PROPOSE_PROSE: &str = "propose_prose";
const PROPOSE_DECISION: &str = "propose_decision";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProseArgs {
    /// Exact, unambiguous wording in the active branch or the author's quoted selection.
    quote: String,
    /// The proposed replacement.
    replacement: String,
    /// A short explanation for the author.
    rationale: String,
}

pub(in crate::ai) fn outline_tool() -> Tool {
    read_tool(READ_OUTLINE, "Reads the work's Outline.", empty_schema())
}

pub(in crate::ai) fn definitions() -> Option<[Tool; 4]> {
    Some([
        outline_tool(),
        Tool::new(
            PROPOSE_DOCUMENT,
            "Offer a card to replace an exact Markdown quote in the body of a root, a branch plan or the Outline, or to change a kit-defined text field of a root. Read the document first. The card waits for the author.",
            schema::<documents::DocumentProposal>()?,
        ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
        Tool::new(
            PROPOSE_PROSE,
            "Offer an exact replacement on the active branch, only if the author requests a prose fix. With a selection, the change must fall inside the quote.",
            schema::<ProseArgs>()?,
        ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
        Tool::new(
            PROPOSE_DECISION,
            "Offer a card to record a plot decision the author has just taken while talking the story through: what holds from now on, the version it replaced and the phrases that told that version. The card shows the whole entry and waits for the author; nothing is recorded unless she accepts it. Only for something she decided, never for a detail, and never one read_decisions lists as decided or refused.",
            schema::<DecisionProposal>()?,
        ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    ])
}

pub(in crate::ai) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let (Some(work), Some(scope)) = (server.work_dir(), server.chat()) else {
        return refused("no conversation is open");
    };
    match name {
        READ_OUTLINE if arguments.is_empty() => {
            if documents::label(work, &server.kit, documents::OUTLINE).is_none() {
                return refused("this work has no Outline");
            }
            match work
                .read(Path::new(documents::OUTLINE))
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
            {
                Some(source) => {
                    server.note(["Escaleta".to_owned()]);
                    server.note_file(documents::OUTLINE, &source);
                    answer(split(&source).body)
                }
                None => refused("the Outline cannot be read"),
            }
        }
        PROPOSE_DOCUMENT => propose_document(server, work, &scope, arguments),
        PROPOSE_DECISION => propose_decision(server, work, &scope, arguments),
        PROPOSE_PROSE => {
            let result = propose_prose(server, work, &scope, arguments);
            if result.is_error == Some(true) && !faults::asks_again(&result) {
                scope.prose_refused();
            }
            result
        }
        _ => refused("unknown chat tool or arguments"),
    }
}

fn propose_document(
    server: &Vivarium,
    work: &store::Directory,
    scope: &Scope,
    arguments: JsonObject,
) -> CallToolResult {
    let Ok(input) = parse::<documents::DocumentProposal>(arguments) else {
        return refused("provide a target, exact quote, replacement, and rationale");
    };
    match documents::proposal(work, &server.kit, &scope.root_types, input) {
        Ok(mut proposal) => {
            let check =
                faults::decided(work, &server.kit).added(&proposal.quote, &proposal.replacement);
            let judged = server
                .asked
                .judge(&proposal.target, &proposal.replacement, &check);
            match judged {
                Ok(warning) => proposal.rationale = faults::warned(&proposal.rationale, warning),
                Err(why) => return refused(why),
            }
            scope.stage_document(proposal);
            answer("proposal staged for the author")
        }
        Err(error) => refused(error.to_string()),
    }
}

fn propose_decision(
    server: &Vivarium,
    work: &store::Directory,
    scope: &Scope,
    arguments: JsonObject,
) -> CallToolResult {
    let Ok(input) = parse::<DecisionProposal>(arguments) else {
        return refused(
            "propose_decision takes a title, what holds now, what it replaced and its retired phrases",
        );
    };
    let config = crate::kit::decisions(&server.kit);
    let day = (server.now)();
    // A decision waits once, whichever conversation offered it.
    let staged = decision::waiting(work, scope.staged_documents());
    match decision::card(
        work,
        (config.as_ref(), &scope.root_types),
        &input,
        (&day, &staged),
    ) {
        Ok(card) => {
            scope.stage_document(card);
            answer("decision staged for the author: nothing is recorded unless she accepts it")
        }
        Err(error) => refused(error.to_string()),
    }
}

fn propose_prose(
    server: &Vivarium,
    work: &store::Directory,
    scope: &Scope,
    arguments: JsonObject,
) -> CallToolResult {
    let Ok(input) = parse::<ProseArgs>(arguments) else {
        return refused("provide an exact quote, replacement, and rationale");
    };
    let Ok(source) = documents::source(work, &scope.branch.id) else {
        return refused("the branch cannot be read");
    };
    let revision = store::hash(source.as_bytes());
    let verse = crate::tree::is_verse(work.path(), &scope.branch.id);
    let document = Document::parse_as(source.clone(), verse);
    let prose = CommentProse::new(&document);
    let range = ChatAnchor::proposal_range(
        scope.selection.as_ref(),
        scope.anchor.as_ref(),
        scope.quote.as_deref(),
        &prose,
        &revision,
        &input.quote,
    );
    let next = range.and_then(|range| prose.splice(range, &input.replacement));
    let safe = !input.rationale.trim().is_empty() && !input.replacement.contains('\0');
    let Some(next) = next.filter(|_| safe) else {
        return refused("the quote does not identify a safe change in the branch passage");
    };
    let check = faults::prose(work, &server.kit).added(&source, next.source());
    let warning = match server
        .asked
        .judge(&scope.branch.id, &input.replacement, &check)
    {
        Ok(warning) => warning,
        Err(why) => return refused(why),
    };
    let Ok(id) = crate::random::uuid() else {
        return refused("could not identify the proposal");
    };
    scope.stage_prose(ProseProposal {
        id,
        quote: input.quote,
        rationale: faults::warned(&input.rationale, warning),
        replacement: input.replacement,
        revision,
    });
    answer(faults::noted("proposal staged on the branch", &check))
}

pub(in crate::ai) fn graph(server: &Vivarium, scope: &Scope) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("no conversation is open");
    };
    let Ok(source) = documents::source(work, &scope.branch.id) else {
        return refused("the branch cannot be read");
    };
    let text = scope
        .quote
        .clone()
        .unwrap_or_else(|| markdown_prose(split(&source).body));
    let Some(context) = roots::review_graph(work, &text) else {
        return refused("the open work has moved");
    };
    server.note(
        context["roots"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|root| root["name"].as_str().map(str::to_owned)),
    );
    answer(context.to_string())
}
