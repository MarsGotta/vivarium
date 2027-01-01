//! What a close and a propagation propose, each for the author to decide.

use rmcp::model::{CallToolResult, JsonObject};

use super::reads::{list_branches, list_roots, read_branch, read_root, read_where_we_are};
use super::{
    LIST_BRANCHES, LIST_ROOTS, READ_BRANCH, READ_ROOT, READ_WHERE_WE_ARE, answer, parse, refused,
};
use crate::notebook::decisions::DecisionProposal;
use crate::team::runs::Errand;
use crate::team::tools::server::Vivarium;
use crate::team::tools::{graph_tools, search_tools};
use crate::team::{closing, proposals};

pub(super) fn call_close(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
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
        server.closing(),
        server.work_dir(),
        parse::<closing::CloseChange>(arguments),
    ) else {
        return refused(
            "propose_change needs an active close, a path, an exact quote and a replacement",
        );
    };
    if !matches!(server.errand(), Some(Errand::Propagation { .. })) {
        let check =
            proposals::fault_decided(work, &server.kit).added(&change.quote, &change.replacement);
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
        server.closing(),
        server.work_dir(),
        parse::<DecisionProposal>(arguments),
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
        server.closing().map(|scope| scope.plan.as_ref()),
        server.work_dir(),
        parse::<closing::PlanProposal>(arguments),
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
        server.closing().map(|scope| scope.practice.as_ref()),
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
        server.closing(),
        server.work_dir(),
        parse::<closing::FunctionProposal>(arguments),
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
        server.closing(),
        server.work_dir(),
        parse::<closing::DiscoveryProposal>(arguments),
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
        server.closing(),
        server.work_dir(),
        parse::<closing::Withdrawal>(arguments),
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
        server.closing().map(|scope| scope.practice.as_ref()),
        server.work_dir(),
        parse::<closing::PracticeProposal>(arguments),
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
        server.closing(),
        server.work_dir(),
        parse::<closing::VoiceProposal>(arguments),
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
