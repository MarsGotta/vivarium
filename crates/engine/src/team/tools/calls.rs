//! The tools the server offers, and what each one does.
//!
//! The list is an allowlist of work reads, review progress and comment proposals.
//! Nothing here writes prose, a root or any file other than a branch's comments file, and every read
//! answers with what the files hold as they are saved.

mod close;
mod commenting;
mod errands;
mod offered;
mod reads;

pub(crate) use commenting::ProposeComment;
pub(crate) use commenting::keep_consistency;
pub(crate) use offered::all;
pub(crate) use offered::discussion_tools;
pub(crate) use offered::empty_schema;
pub(crate) use offered::for_canon;
pub(crate) use offered::for_chat;
pub(crate) use offered::for_close;
pub(crate) use offered::for_lessons;
pub(crate) use offered::for_migration;
pub(crate) use offered::for_presence;
pub(crate) use offered::for_propagation;
pub(crate) use offered::read_tool;
pub(crate) use offered::schema;
pub(crate) use reads::can_read;
pub(crate) use reads::can_read_node;
#[cfg(test)]
pub(crate) use reads::on_reading_again;

use close::call_close;
use commenting::{discuss, propose_comment};
use errands::{call_lessons, call_migration, propose_attribution, propose_presence};
use reads::{begin_lens, list_branches, list_roots, read_branch, read_root, read_where_we_are};
use rmcp::model::{CallToolResult, ContentBlock, JsonObject};
use serde::Deserialize;

use crate::roots;
use crate::team::runs::Errand;
use crate::team::tools::server::Vivarium;
use crate::team::tools::{
    graph_tools, memory_reads, memory_tools, named, search_tools, skill_tools, story,
};
use crate::team::{chat, drafts, proposals};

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

const READ_REJECTIONS: &str = "read_rejections";
const PROPOSE_PREFERENCE: &str = "propose_preference";

/// What the tool called `name` answers with.
pub(crate) fn call(server: &Vivarium, name: &str, mut arguments: JsonObject) -> CallToolResult {
    match named::resolve(server, name, &mut arguments) {
        Ok(()) => named::hinted(dispatch(server, name, arguments)),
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
    match server.errand() {
        Some(Errand::Migration(scope)) => call_migration(server, scope, name, arguments),
        Some(Errand::Marks(scope)) => proposals::call(scope, name, arguments),
        Some(Errand::Lessons(scope)) => call_lessons(scope, server.directory(), name, arguments),
        Some(Errand::Canon(scope)) if name == PROPOSE_ATTRIBUTION => {
            propose_attribution(scope, arguments)
        }
        Some(Errand::Presence(scope)) if name == PROPOSE_PRESENCE => {
            propose_presence(scope, arguments)
        }
        _ => call_shared(server, name, arguments),
    }
}

/// The tools a work's runs share: the author's skills, memories and story reads, then the close's and
/// the review's or chat's own.
fn call_shared(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    if skill_tools::handles(name) {
        return skill_tools::call(server, name, arguments);
    }
    if memory_reads::handles(name) {
        return memory_reads::call(server, name, arguments);
    }
    if memory_tools::handles(name) {
        return memory_tools::call(server, name, arguments);
    }
    if story::handles(name) {
        return story::call(server, name, arguments);
    }
    if server.closing().is_some() {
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
    if name != drafts::PROPOSE {
        return chat::call(server, name, arguments);
    }
    match server.chat() {
        Some(scope) => drafts::propose(server, &scope, arguments),
        None => refused("no draft was requested"),
    }
}

/// The arguments of a tool call, as the tool's own type; none when they are not what it takes.
pub(crate) fn parse<T: for<'de> Deserialize<'de>>(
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
pub(crate) fn answer(text: impl Into<String>) -> CallToolResult {
    let text = roots::words_in_an_answer(&text.into());
    CallToolResult::success(vec![ContentBlock::text(text)])
}

/// What a tool answers with when it did not: a message the assistant can read, and no error of the
/// protocol, which would hide it.
pub(crate) fn refused(why: impl Into<String>) -> CallToolResult {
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
}
