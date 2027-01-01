//! The comments a run leaves on a part, and the answer a discussion gives in a thread.

use rmcp::model::{CallToolResult, JsonObject};
use schemars::JsonSchema;
use serde::Deserialize;

use super::reads::branch_source;
use super::{BEGIN_LENS, PROPOSE_COMMENT, READ_THREAD, REPLY, answer, parse, refused};
use crate::base::error::EngineError;
use crate::kit::CommentLabel;
use crate::roots;
use crate::store::Directory;
use crate::team::event::TeamEvent;
use crate::team::proposals;
use crate::team::review::{self, Discussion};
use crate::team::tools::server::Vivarium;
use crate::tree;
use crate::writing::comments::{self, Comment, Place, Proposal};
use crate::writing::payload::CommentCreated;

/// What `propose_comment` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProposeComment {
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

/// What a discussion answers itself: none for a read, which is answered as in any other run.
pub(super) fn discuss(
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
            let verse = tree::is_verse(work.path(), &scope.branch);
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

pub(super) fn propose_comment(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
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
    if let Some(scope) = server.scope.as_ref().filter(|scope| scope.consistency) {
        return queue_consistency(work, scope, asked);
    }
    if already_said(server, work, &file, &asked.quote) {
        return answer("that quote already has a comment; go on with the next one");
    }
    let at = (server.now)();
    let proposal = as_proposal(&asked, server.scope.as_deref(), &at);
    match (server.write)(work, &file, &[proposal], server.scope.as_deref()) {
        Ok(comments) => left(server, asked.branch, comments, &note),
        Err(error) => not_kept(server, &error),
    }
}

/// Tells the app of the comment that was kept, and the assistant its id with what is worth a look in it.
fn left(
    server: &Vivarium,
    branch: String,
    comments: Vec<Comment>,
    note: &proposals::Check,
) -> CallToolResult {
    let Some(comment) = comments.into_iter().next() else {
        return refused("the comment was not saved");
    };
    if let Some(scope) = &server.scope {
        scope.found(&comment.id);
    }
    let kept = serde_json::json!({ "id": comment.id, "status": comment.status });
    emit_comment(server, branch, comment);
    answer(proposals::fault_noted(&kept.to_string(), note))
}

/// A quote that is not there is the assistant's to correct; a file that cannot be written is not.
fn not_kept(server: &Vivarium, error: &EngineError) -> CallToolResult {
    if matches!(error, EngineError::Io(_) | EngineError::SaveFailed(_)) {
        server.broke();
    }
    refused(error.to_string())
}

/// Holds a comment whose suggested text adds what the author ruled out, or warns her in its rationale;
/// what is left for the assistant to weigh comes back.
fn check_comment(
    server: &Vivarium,
    work: &Directory,
    asked: &mut ProposeComment,
) -> Result<proposals::Check, CallToolResult> {
    let Some(replacement) = asked.proposal.as_deref() else {
        return Ok(proposals::Check::default());
    };
    let verse = tree::is_verse(work.path(), &asked.branch);
    let whole = branch_source(work, &asked.branch).ok().and_then(|source| {
        let next = proposals::spliced(&source, verse, &asked.quote, replacement)?;
        Some((source, next))
    });
    let check = match &whole {
        Some((before, after)) => proposals::fault_prose(work, &server.kit).added(before, after),
        // A quote that is nowhere is refused further on; its words alone can still be checked.
        None => proposals::fault_decided(work, &server.kit).added(&asked.quote, replacement),
    };
    let warning = server
        .asked()
        .judge(&asked.branch, replacement, &check)
        .map_err(refused)?;
    asked.rationale = proposals::fault_warned(&asked.rationale, warning);
    Ok(check)
}

/// The work and the branch file a comment is for, or what to tell the assistant.
fn comment_target<'a>(
    server: &'a Vivarium,
    branch: &str,
) -> Result<(&'a Directory, std::path::PathBuf), CallToolResult> {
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
fn already_said(server: &Vivarium, work: &Directory, file: &std::path::Path, quote: &str) -> bool {
    let Some(scope) = server
        .scope
        .as_ref()
        .filter(|scope| scope.skips_commented() || scope.is_second_reading())
    else {
        return false;
    };
    let mut said = comments::said_of(work, file, quote);
    if scope.is_second_reading() {
        said.retain(|comment| comment.open || comment.second_reading);
    }
    for comment in said.iter().filter(|comment| comment.open) {
        scope.found(&comment.id);
    }
    !said.is_empty()
}

fn queue_consistency(
    work: &Directory,
    scope: &review::Scope,
    asked: ProposeComment,
) -> CallToolResult {
    if asked.label != CommentLabel::Continuidad || !scope.permits(&asked.branch) {
        return refused("consistency only accepts continuity comments on the checked branch");
    }
    let verse = tree::is_verse(work.path(), &asked.branch);
    let place = branch_source(work, &asked.branch)
        .ok()
        .and_then(|source| Place::quoted(source, verse, &asked.quote));
    let Some(place) = place else {
        return refused(
            "the quote could not be located in the checked prose; propose it again with an exact, unambiguous quote",
        );
    };
    if scope.queue(asked, place) {
        answer("Finding held until the integrity audit passes")
    } else {
        refused("read the checked branch with read_branch before proposing a finding")
    }
}

pub(crate) fn keep_consistency(server: &Vivarium, scope: &review::Scope) -> bool {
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
        .filter(|(asked, _)| {
            said.insert((asked.quote.as_str(), asked.root.as_deref()))
                && !has_finding((work, &file), scope, asked)
        })
        .map(|(asked, place)| Proposal {
            place: Some(place),
            ..as_proposal(asked, Some(scope), &at)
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
    (work, file): (&Directory, &std::path::Path),
    scope: &review::Scope,
    asked: &ProposeComment,
) -> bool {
    let mut said = comments::said_of(work, file, &asked.quote);
    said.retain(|comment| comment.root == asked.root);
    for comment in said.iter().filter(|comment| comment.open) {
        scope.found(&comment.id);
    }
    !said.is_empty()
}

fn as_proposal<'a>(
    asked: &'a ProposeComment,
    scope: Option<&'a review::Scope>,
    at: &'a str,
) -> Proposal<'a> {
    Proposal {
        quote: &asked.quote,
        label: Some(asked.label),
        root: asked.root.as_deref(),
        within: scope.and_then(review::Scope::selection),
        place: None,
        rationale: &asked.rationale,
        proposal: asked.proposal.as_deref(),
        model: scope.and_then(review::Scope::model),
        second_reading: scope.is_some_and(review::Scope::is_second_reading),
        at,
    }
}

fn emit_comment(server: &Vivarium, branch_id: String, comment: Comment) {
    let created = CommentCreated {
        work_id: server.work.clone(),
        branch_id,
        comment,
    };
    (server.tell)(TeamEvent::CommentCreated(Box::new(created)));
}

fn validate_comment_root(work: &Directory, asked: &ProposeComment) -> Result<(), &'static str> {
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

#[cfg(test)]
mod tests {
    use super::super::offered::all;
    use super::*;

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
