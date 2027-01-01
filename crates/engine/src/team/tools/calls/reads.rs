//! The reads of the work: its parts, its roots and «Dónde estamos», as far as the run may read them.

use rmcp::model::{CallToolResult, JsonObject};
use schemars::JsonSchema;
use serde::Deserialize;
use vivarium_core::split;

use super::{answer, parse, refused};
use crate::roots;
use crate::store::Directory;
use crate::team::runs::Errand;
use crate::team::tools::server::Vivarium;
use crate::team::tools::{story, version_reads};
use crate::tree;

/// What `read_branch` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ReadBranch {
    /// The branch's identifier, as `list_branches` gives it.
    branch: String,
    /// "list" for the versions kept of the part, with their days and names, or one of their ids
    /// to read what it said. Leave it out for the text as it is now.
    version: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ReadRoot {
    /// The work-relative root id from list_roots.
    root: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct BeginLens {
    /// The id of the next lens listed in the review prompt.
    lens: String,
}

pub(super) fn list_branches(server: &Vivarium) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let listing = story::branches_listing(server, work);
    if !work.is_current() {
        return refused("the open work has moved");
    }
    answer(listing.to_string())
}

pub(super) fn read_branch(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<ReadBranch>(arguments) else {
        return refused("read_branch takes the identifier of a branch and optionally a version");
    };
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    // An earlier version is never the part as it is, so it does not count as having read it.
    if let Some(version) = asked.version.as_deref() {
        return version_reads::read(server, work, &asked.branch, version);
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
    work: &Directory,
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
pub(crate) fn can_read(server: &Vivarium, work: &Directory, branch: &str) -> bool {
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
pub(crate) fn can_read_node(server: &Vivarium, node: &tree::Node) -> bool {
    can_read_if(server, &node.id, || true, || node.firm)
}

fn can_read_if(
    server: &Vivarium,
    branch: &str,
    exists: impl FnOnce() -> bool,
    published: impl FnOnce() -> bool,
) -> bool {
    if let Some(Errand::Presence(scope)) = server.errand()
        && !scope.branches.iter().any(|allowed| allowed == branch)
    {
        return false;
    }
    if server.closing().is_some_and(|scope| {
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

pub(super) fn branch_source(work: &Directory, branch: &str) -> std::io::Result<String> {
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
        .is_some_and(|work| tree::is_verse(work.path(), branch));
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

pub(super) fn list_roots(server: &Vivarium) -> CallToolResult {
    match story::Ctx::new(server) {
        Ok(ctx) => answer(story::roots_listing(&ctx).to_string()),
        Err(refusal) => refusal,
    }
}

pub(super) fn read_root(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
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
            let at = story::run_branch(server);
            answer(roots::Pages::read(work, &server.kit, at).page(&id, &told))
        }
        None => unread(),
    }
}

pub(super) fn begin_lens(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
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

pub(super) fn read_where_we_are(server: &Vivarium) -> CallToolResult {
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
