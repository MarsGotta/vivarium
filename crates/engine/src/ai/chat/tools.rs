//! Chat-only reads and proposals. Tool calls can stage a suggestion but cannot save a file.

use std::path::Path;

use rmcp::model::{CallToolResult, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::Deserialize;
use vivarium_core::{CommentProse, Document, split};

use super::{ChatAnchor, Scope, decision, documents, opens, run::ProseProposal};
use crate::ai::close::DecisionProposal;
use crate::ai::tools::{answer, empty_schema, parse, read_tool, refused, schema};
use crate::ai::{Vivarium, faults};
use crate::store;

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
    read_tool(
        READ_OUTLINE,
        "Use this to read the work's Outline, the Escaleta.",
        empty_schema(),
    )
}

pub(in crate::ai) fn definitions() -> Option<[Tool; 5]> {
    Some([
        outline_tool(),
        Tool::new(
            PROPOSE_DOCUMENT,
            "Use this to offer a change to a root, a branch plan or the Outline: a card that replaces an exact Markdown quote, or changes a text field the kit defines for a root. Read the document first. It waits for the author.",
            schema::<documents::DocumentProposal>()?,
        ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
        Tool::new(
            PROPOSE_PROSE,
            "Use this only when the author asks to fix prose: it offers an exact replacement on the open part. With a selection, the change must fall inside it.",
            schema::<ProseArgs>()?,
        ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
        Tool::new(
            PROPOSE_DECISION,
            "Use this when the author has just decided something about the plot while talking it through, never for a detail: a card with what holds from now on, the version it replaces and the phrases that told it. Nothing is recorded unless she accepts it.",
            schema::<DecisionProposal>()?,
        ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
        opens::definition()?,
    ])
}

pub(in crate::ai) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    let (Some(work), Some(scope)) = (server.work_dir(), server.chat()) else {
        return refused("no conversation is open");
    };
    match name {
        READ_OUTLINE if arguments.is_empty() => read_outline(server, work),
        opens::OPEN_IN_APP => opens::call(server, work, &scope, arguments),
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

fn read_outline(server: &Vivarium, work: &store::Directory) -> CallToolResult {
    if documents::label(work, &server.kit, documents::OUTLINE).is_none() {
        return refused("this work has no Outline");
    }
    let bytes = work.read(Path::new(documents::OUTLINE)).ok();
    match bytes.and_then(|bytes| String::from_utf8(bytes).ok()) {
        Some(source) => {
            server.note(["Escaleta".to_owned()]);
            server.note_file(documents::OUTLINE, &source);
            answer(split(&source).body)
        }
        None => refused("the Outline cannot be read"),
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
                .asked()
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
    let Some(part) = scope.part() else {
        return refused(
            "this question is about the whole work: tell the author which part to open, and propose the change there",
        );
    };
    let Ok(source) = documents::source(work, part) else {
        return refused("the branch cannot be read");
    };
    let revision = store::hash(source.as_bytes());
    let verse = crate::tree::is_verse(work.path(), part);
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
    let warning = match server.asked().judge(part, &input.replacement, &check) {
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
