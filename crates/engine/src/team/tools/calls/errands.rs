//! The tools of the runs that have one errand: attributing the canon, who is present, lessons and bringing a folder in.

use rmcp::model::{CallToolResult, JsonObject};
use schemars::JsonSchema;
use serde::Deserialize;

use super::{
    LIST_LEGACY_FILES, PROPOSE_GROUP, PROPOSE_PREFERENCE, READ_LEGACY_FILE, READ_REJECTIONS,
    answer, parse, refused,
};
use crate::store::Directory;
use crate::team::tools::server::Vivarium;
use crate::team::{memory, proposals, runs};

pub(super) fn call_lessons(
    scope: &runs::LessonsScope,
    work: &Directory,
    name: &str,
    arguments: JsonObject,
) -> CallToolResult {
    match name {
        READ_REJECTIONS if arguments.is_empty() => {
            let known = memory::known_rules(work);
            answer(serde_json::json!({ "labels": scope.groups, "rules": known }).to_string())
        }
        PROPOSE_PREFERENCE => match parse::<runs::Preference>(arguments) {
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

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ReadLegacyFile {
    /// The file's path inside the folder, as list_legacy_files gives it.
    path: String,
}

pub(super) fn propose_presence(
    scope: &proposals::PresenceScope,
    arguments: JsonObject,
) -> CallToolResult {
    use crate::team::proposals::PresenceOutcome as Outcome;
    let Ok(asked) = parse::<proposals::Presence>(arguments) else {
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

pub(super) fn propose_attribution(
    scope: &proposals::CanonScope,
    arguments: JsonObject,
) -> CallToolResult {
    match parse::<proposals::Attributions>(arguments) {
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

pub(super) fn call_migration(
    server: &Vivarium,
    scope: &proposals::MigrationScope,
    name: &str,
    arguments: JsonObject,
) -> CallToolResult {
    let Some(folder) = server.work_dir() else {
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
        PROPOSE_GROUP => match parse::<proposals::MigrationProposal>(arguments) {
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
    scope: &proposals::MigrationScope,
    folder: &Directory,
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
