//! The versions of a part, for `read_branch`: when each was made and under what name, and what one
//! of them said. Read from the space's history, never written.

use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use vivarium_core::split;

use super::Vivarium;
use super::story::day;
use super::tools::{answer, can_read, refused};
use crate::store::{self, Directory};

const MOST_VERSIONS: usize = 60;

/// What `read_branch` answers when `version` is asked: the list, or the words of one.
pub(super) fn read(
    server: &Vivarium,
    work: &Directory,
    branch: &str,
    version: &str,
) -> CallToolResult {
    let file = server
        .branch_file(work, branch)
        .filter(|_| can_read(server, work, branch));
    let (Some(file), Some(space)) = (file, work.path().parent()) else {
        return refused(format!("there is no branch called {branch} in this work"));
    };
    let Some(versions) = store::list(space, &file) else {
        return refused("the versions of this part could not be read");
    };
    if version == "list" {
        let now = (server.now)();
        let listed: Vec<Value> = versions
            .iter()
            .take(MOST_VERSIONS)
            .map(|found| {
                json!({
                    "version": found.id, "day": day(found.at.into(), &now),
                    "name": found.subject, "madeByVivarium": found.automatic,
                })
            })
            .collect();
        let told = json!({
            "branch": branch, "versions": listed, "total": versions.len(),
            "note": "Newest first. read_branch with one of these as version gives what it said.",
        });
        return answer(told.to_string());
    }
    let said = versions
        .iter()
        .find(|found| found.id == version)
        .and_then(|found| store::bytes_of(space, &found.id, &file))
        .and_then(|bytes| String::from_utf8(bytes).ok());
    match said {
        Some(source) => answer(vivarium_core::with_media_stand_ins(split(&source).body)),
        None => refused(format!(
            "there is no version {version} of this part: read_branch with version \"list\" gives them"
        )),
    }
}
