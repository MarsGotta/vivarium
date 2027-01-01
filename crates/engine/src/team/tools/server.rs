//! The server itself: the tools of the open work, on 127.0.0.1 only, behind the bearer token of the
//! run. A request that does not carry the token is refused before anything else looks at it.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};
use tokio_util::sync::CancellationToken;
use vivarium_core::Kit;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::kit;
use crate::store::Directory;
use crate::team::event::Tell;
use crate::team::review::Scope;
use crate::team::runs::{Errand, Sent};
use crate::team::tools::desk::{self, Desk, Handed, Receipt};
use crate::team::tools::{CommentWriter, Now, calls, instructions, named, needs, story};
use crate::team::{assistants, chat, closing, proposals};
use crate::tree;

#[cfg(test)]
use crate::team::memory;

#[cfg(test)]
use crate::team::review;

#[cfg(test)]
use crate::team::runs;

/// The path the tools are served on.
pub(crate) const PATH: &str = "/mcp";

/// What a tool call works on: the open work, the tools it may call, and the channel the app listens to.
#[derive(Clone)]
pub(crate) struct Vivarium {
    directory: Directory,
    /// The open work's id; none, and so empty, for a run in no work.
    pub(crate) work: String,
    pub(crate) kit: Arc<Kit>,
    pub(crate) tell: Tell,
    pub(crate) now: Now,
    pub(crate) write: CommentWriter,
    pub(crate) tools: Arc<Vec<Tool>>,
    pub(crate) scope: Option<Arc<Scope>>,
    chat: Option<chat::Slot>,
    /// What a run that only proposes was sent to do.
    errand: Option<Arc<Sent>>,
    pub(crate) story: Option<Arc<story::Host>>,
    /// How many tool calls have reached this server since it started, whatever it answered.
    pub(crate) calls: Arc<AtomicUsize>,
    /// What the model of this run has been handed whole: each run starts with nothing. A live
    /// conversation's is in its slot.
    desk: Arc<Desk>,
    /// What the call being answered hands over, until all of it has gone out.
    handed: Arc<Mutex<Handed>>,
}

impl Vivarium {
    pub(crate) fn new(
        work: String,
        directory: Directory,
        kit: Arc<Kit>,
        tell: Tell,
        now: Now,
        write: CommentWriter,
    ) -> Option<Self> {
        let tools = offer(&kit, calls::all(false)?)?;
        Some(Self {
            directory,
            work,
            kit,
            tell,
            now,
            write,
            tools,
            scope: None,
            chat: None,
            errand: None,
            story: None,
            calls: Arc::default(),
            desk: Arc::default(),
            handed: Arc::default(),
        })
    }

    /// The tools of a run on a document or a folder that is in no work. It has no work's id, which none of its tools
    /// asks for, and it proposes no comments.
    pub(crate) fn apart_from_a_work(
        directory: Directory,
        kit: Arc<Kit>,
        tell: Tell,
        now: Now,
    ) -> Option<Self> {
        let refuse: CommentWriter = Arc::new(|_, _, _, _| {
            Err(EngineError::Invalid(
                "this run proposes no comments".to_owned(),
            ))
        });
        Self::new(String::new(), directory, kit, tell, now, refuse)
    }

    /// Lends the tools what they read of the kit's data beyond the work's folder.
    pub(crate) fn with_story(mut self, host: story::Host) -> Self {
        self.story = Some(Arc::new(host));
        self
    }

    pub(crate) fn directory(&self) -> &Directory {
        &self.directory
    }

    /// What the work calls its things: its types of branch and its kinds of root, to tell one server from another.
    pub(crate) fn words(&self) -> String {
        let kinds = self.story.as_ref().map(|host| &host.root_types);
        format!("{:?}{kinds:?}", self.kit)
    }

    pub(crate) fn for_review(mut self, scope: Arc<Scope>) -> Option<Self> {
        self.desk = Arc::default();
        self.tools = offer(
            &self.kit,
            if scope.discussion.is_some() {
                calls::discussion_tools()?
            } else {
                calls::all(true)?
            },
        )?;
        self.scope = Some(scope);
        Some(self)
    }

    /// The server as a review of one branch sees it, for the tests of what a run may read.
    #[cfg(test)]
    pub(crate) fn reviewing(self, branch: &str) -> Option<Self> {
        self.reviewed(branch, None)
    }

    /// The server as the run that answers in the thread of `comment` sees it.
    #[cfg(test)]
    pub(crate) fn discussing(
        self,
        branch: &str,
        comment: crate::writing::comments::Comment,
    ) -> Option<Self> {
        let thread = review::Discussion::new(comment, Box::new(|_, _| Ok(())));
        self.reviewed(branch, Some(Arc::new(thread)))
    }

    #[cfg(test)]
    fn reviewed(self, branch: &str, discussion: Option<Arc<review::Discussion>>) -> Option<Self> {
        let target = review::ReviewTarget {
            consistency: false,
            work_id: String::new(),
            branch_id: branch.to_owned(),
            selection: None,
            lenses: Vec::new(),
            discussion,
            skip_commented: false,
            copyedit: false,
            reading: None,
            avoid: Vec::new(),
            second_reading: None,
            journal: None,
            watch: None,
        };
        let scope = Scope::new(target, tokio_util::sync::CancellationToken::new());
        scope.ready();
        self.for_review(Arc::new(scope))
    }

    pub(crate) fn for_chat(self, scope: Arc<chat::Scope>) -> Option<Self> {
        self.for_chat_slot(chat::Slot::new(scope))
    }

    /// The server of a conversation whose live process outlives each reply: the slot holds the reply
    /// the tools answer for.
    pub(crate) fn for_chat_slot(mut self, slot: chat::Slot) -> Option<Self> {
        let scope = slot.get();
        self.tools = offer(&self.kit, calls::for_chat(scope.drafting, scope.prepare)?)?;
        self.desk = slot.desk();
        self.chat = Some(slot);
        Some(self)
    }

    /// Whether the review under way may comment on `branch` yet, for the tests of what it has read.
    #[cfg(test)]
    pub(crate) fn may_comment_on(&self, branch: &str) -> bool {
        let scope = self.scope.as_ref();
        scope.is_some_and(|scope| scope.permits_write(std::path::Path::new(branch)))
    }

    /// The server as a chat answering the turn `turn_id` sees it, for the tests of what it may read.
    #[cfg(test)]
    pub(crate) fn chatting(self, branch: &str, turn_id: &str) -> Option<Self> {
        self.for_chat(Arc::new(chat::Scope::for_test(branch, turn_id)))
    }

    /// The server as a chat of a work with these root types sees it, for the tests of what it may propose.
    #[cfg(test)]
    pub(crate) fn chatting_with(
        self,
        branch: &str,
        turn_id: &str,
        types: Arc<[crate::kit::payload::RootType]>,
    ) -> Option<Self> {
        let mut scope = chat::Scope::for_test(branch, turn_id);
        scope.root_types = types;
        self.for_chat(Arc::new(scope))
    }

    /// The server as a draft of `branch` sees it, for the tests of what it may propose.
    #[cfg(test)]
    pub(crate) fn drafting(self, branch: &str) -> Option<Self> {
        let mut scope = chat::Scope::for_test(branch, "turn");
        scope.drafting = true;
        self.for_chat(Arc::new(scope))
    }

    /// The server as a close of `branch` sees it, or a propagation, which keeps what it is given
    /// through `write`, for the tests of what it may propose.
    #[cfg(test)]
    pub(crate) fn closing_of(
        self,
        branch: &str,
        write: closing::CloseWriter,
        propagation: bool,
    ) -> Option<Self> {
        let scope = closing::CloseScope {
            write,
            ..closing::CloseScope::for_test(branch)
        };
        let errand = if propagation {
            let prompt = String::new();
            Errand::Propagation { prompt, scope }
        } else {
            Errand::Close(scope)
        };
        runs::serving(self, errand)
    }

    /// The server as the chat of «Preparar el equipo» sees it, for the tests of its one extra read.
    #[cfg(test)]
    pub(crate) fn preparing(self, branch: &str, turn_id: &str) -> Option<Self> {
        let mut scope = chat::Scope::for_test(branch, turn_id);
        scope.prepare = true;
        self.for_chat(Arc::new(scope))
    }

    /// The conversation reply the tools answer for, when this server is a chat's.
    pub(crate) fn chat(&self) -> Option<Arc<chat::Scope>> {
        self.chat.as_ref().map(chat::Slot::get)
    }

    /// The server of a run that only proposes, with the tools of its errand.
    pub(crate) fn on_errand(mut self, sent: Arc<Sent>) -> Option<Self> {
        self.desk = Arc::default();
        self.tools = offer(&self.kit, sent.errand.tools()?)?;
        self.errand = Some(sent);
        Some(self)
    }

    /// What the tools of a close work on, which a propagation's work on too.
    pub(crate) fn closing(&self) -> Option<&closing::CloseScope> {
        match self.errand()? {
            Errand::Close(scope) | Errand::Propagation { scope, .. } => Some(scope),
            _ => None,
        }
    }

    pub(crate) fn errand(&self) -> Option<&Errand> {
        self.errand.as_ref().map(|sent| &sent.errand)
    }

    /// The folder of the open work, when it is still there.
    pub(crate) fn work_dir(&self) -> Option<&Directory> {
        (self
            .scope
            .as_ref()
            .is_none_or(|scope| !scope.stop.is_cancelled())
            && self.chat().is_none_or(|chat| !chat.stop.is_cancelled())
            && self
                .errand
                .as_ref()
                .is_none_or(|sent| !sent.stop.is_cancelled())
            && self.directory.is_current())
        .then_some(&self.directory)
    }

    /// The tray proposals the chat's reply holds so far, for the tests of what the tools propose.
    #[cfg(test)]
    pub(crate) fn held_tray(&self) -> Vec<(memory::AgentLayer, memory::Stored)> {
        self.chat().map(|chat| chat.held_tray()).unwrap_or_default()
    }

    /// The cards the chat's reply holds so far, for the tests of what the tools propose.
    #[cfg(test)]
    pub(crate) fn held_cards(&self) -> Vec<chat::ChatProposal> {
        self.chat()
            .map(|chat| chat.staged_documents())
            .unwrap_or_default()
    }

    /// The cards of changes the chat's reply holds so far.
    #[cfg(test)]
    pub(crate) fn held_changes(&self) -> Vec<proposals::ChangeCard> {
        self.chat()
            .map(|chat| chat.staged_changes())
            .unwrap_or_default()
    }

    /// The rationales of the prose the chat's reply proposes, for the tests of what the tools say.
    #[cfg(test)]
    pub(crate) fn held_prose(&self) -> Vec<String> {
        self.chat()
            .map(|chat| chat.held_prose())
            .unwrap_or_default()
    }

    /// The kit the tools read, for the tests of what reads it beside them.
    #[cfg(test)]
    pub(crate) fn kit(&self) -> &Kit {
        &self.kit
    }

    /// The tools this server offers: each name with whether it only reads, for the tests of a scope.
    #[cfg(test)]
    pub(crate) fn offered(&self) -> Vec<(String, bool)> {
        self.tools
            .iter()
            .map(|tool| {
                let reads = tool
                    .annotations
                    .as_ref()
                    .and_then(|annotations| annotations.read_only_hint)
                    == Some(true);
                (tool.name.to_string(), reads)
            })
            .collect()
    }

    /// The same work's tools for a run of their own: with nothing handed to it yet.
    #[cfg(test)]
    pub(crate) fn apart(&self) -> Self {
        Self {
            desk: Arc::default(),
            handed: Arc::default(),
            ..self.clone()
        }
    }

    /// Whether the model was handed the whole answer of the read called `tool`, for the tests.
    #[cfg(test)]
    pub(crate) fn handed_whole(&self, tool: &str) -> bool {
        self.has_read(tool)
    }

    /// What the author has been told the team read so far, when this server is a chat's.
    #[cfg(test)]
    pub(crate) fn told_as_read(&self) -> Vec<String> {
        self.chat()
            .map(|chat| chat.read_so_far())
            .unwrap_or_default()
    }

    /// What the run tells the model it is for.
    #[cfg(test)]
    pub(crate) fn told_at_start(&self) -> &'static str {
        instructions::of(self)
    }

    /// The descriptions of the tools this run offers, each with its tool.
    #[cfg(test)]
    pub(crate) fn descriptions(&self) -> Vec<(String, String)> {
        self.tools
            .iter()
            .map(|tool| {
                let said = tool.description.as_deref().unwrap_or_default();
                (tool.name.to_string(), said.to_owned())
            })
            .collect()
    }

    /// Runs a tool without asking whether the run may call it, for the tests of what it answers.
    #[cfg(test)]
    pub(crate) fn try_tool(
        &self,
        name: &str,
        arguments: rmcp::model::JsonObject,
    ) -> CallToolResult {
        calls::call(self, name, arguments)
    }

    /// A call as an assistant makes it, with the scope taking note of it, and how a run that stopped on an error would end.
    #[cfg(test)]
    pub(crate) fn call_as_agent(
        &self,
        name: &str,
        arguments: rmcp::model::JsonObject,
    ) -> (CallToolResult, Option<crate::team::payload::ReviewStage>) {
        let result = self.run_tool(name, arguments);
        let outcome = self
            .scope
            .as_ref()
            .map(|scope| scope.outcome(crate::team::payload::ReviewStage::Error, false));
        (result, outcome)
    }

    /// Says, once the answer being given has gone out whole, that the team read `labels`.
    pub(crate) fn note(&self, labels: impl IntoIterator<Item = String>) {
        lock(&self.handed).labels.extend(labels);
    }

    /// Says, once the answer being given has gone out whole, that it was the file `id` as `source` has it.
    pub(crate) fn note_file(&self, id: &str, source: &str) {
        lock(&self.handed).receipts.push(Receipt::file(id, source));
    }

    /// What the read called `name` answers, for the message that starts a run, with what it hands over.
    pub(crate) fn ahead(
        &self,
        name: &str,
        arguments: &serde_json::Value,
    ) -> Result<(String, Handed), String> {
        let call = self.for_one_call();
        let arguments = arguments.as_object().cloned().unwrap_or_default();
        let asked = reads_archive(name, &arguments);
        let result = calls::call(&call, name, arguments);
        let mut handed = std::mem::take(&mut *lock(&call.handed));
        handed.archive = read_archive(asked, &result);
        let text = match result.content.as_slice() {
            [ContentBlock::Text(text)] => text.text.clone(),
            _ => return Err(format!("{name} did not answer with text")),
        };
        if result.is_error == Some(true) {
            Err(text)
        } else {
            Ok((text, handed))
        }
    }

    /// The server for one call: what that call hands over is its own, whatever else is being answered.
    fn for_one_call(&self) -> Self {
        Self {
            handed: Arc::default(),
            ..self.clone()
        }
    }

    /// Says that the engine could not write what a proposal asked for: no fault of the assistant's, and the
    /// run cannot be taken for finished.
    pub(crate) fn broke(&self) {
        lock(&self.handed).broke = true;
    }

    /// Whether this run may call the tool `name`.
    pub(crate) fn offers(&self, name: &str) -> bool {
        self.tools.iter().any(|tool| tool.name == name)
    }

    /// The proposals this run has already been asked to look at again.
    pub(crate) fn asked(&self) -> &proposals::Seen {
        &self.desk.asked
    }

    /// Puts in front of the model what its first message already carries, before it asks for anything.
    pub(crate) fn give(&self, receipts: impl IntoIterator<Item = Receipt>) {
        self.desk.deliver(receipts);
    }

    /// Whether the model has the file `id` in front of it as `source` has it now.
    pub(crate) fn has_file(&self, id: &str, source: &str) -> bool {
        self.names(id)
            .iter()
            .any(|name| self.has(&Receipt::file(name, source)))
    }

    /// Whether the model was handed the whole answer of the read called `tool`.
    pub(crate) fn has_read(&self, tool: &str) -> bool {
        self.has(&Receipt::read(tool))
    }

    /// Whether the model was handed `what`, as it is now or as it was.
    pub(crate) fn had(&self, what: &str) -> bool {
        self.names(what).iter().any(|name| {
            self.desk.had(name) || self.chat().is_some_and(|chat| chat.had_been_given(name))
        })
    }

    /// `what`, and where it was before the author moved it: what was read of a part stays read.
    fn names(&self, what: &str) -> Vec<String> {
        let moves = crate::team::chat::moves(&self.directory);
        std::iter::once(what)
            .chain(moves.past(what))
            .map(str::to_owned)
            .collect()
    }

    fn has(&self, receipt: &Receipt) -> bool {
        self.desk.has(receipt) || self.chat().is_some_and(|chat| chat.was_given(receipt))
    }

    fn run_tool(&self, name: &str, mut arguments: rmcp::model::JsonObject) -> CallToolResult {
        if !self.offers(name) {
            return calls::refused(format!("there is no tool called {name}"));
        }
        if name == desk::READ_MORE {
            return self.read_more(arguments);
        }
        if let Some(refusal) = self.not_yet(name, &mut arguments) {
            return refusal;
        }
        let read_target = self.scope.as_ref().is_some_and(|scope| {
            name == "read_branch"
                && arguments.get("branch").and_then(serde_json::Value::as_str)
                    == Some(&scope.branch)
        });
        let asked = reads_archive(name, &arguments);
        let call = self.for_one_call();
        let result = calls::call(&call, name, arguments);
        let archive = read_archive(asked, &result);
        // tool:after — the engine's own event: the chat's turn counts the call for its journal.
        if let Some(chat) = self.chat() {
            chat.tool_called(name, archive && result.is_error != Some(true));
        }
        let mut handed = std::mem::take(&mut *lock(&call.handed));
        // A refusal is told to the assistant, which goes on with what it has: a bad root, a quote that is not
        // there or an argument it got wrong is no failure of the run. What the engine could not write is.
        if let Some(scope) = &self.scope {
            let refused = result.is_error == Some(true);
            scope.record_tool(name, read_target, refused);
            if handed.broke {
                scope.fail();
            }
        }
        handed.target = read_target;
        handed.receipts.push(Receipt::read(name));
        handed.archive = archive;
        self.hand_over(result, handed)
    }

    /// Why the call cannot be made yet, after a name in it was taken for its id: the reads a proposal
    /// needs are looked for by id.
    fn not_yet(
        &self,
        name: &str,
        arguments: &mut rmcp::model::JsonObject,
    ) -> Option<CallToolResult> {
        if let Err(which) = named::resolve(self, name, arguments) {
            return Some(calls::refused(which));
        }
        let missing = needs::missing(self, name, arguments)?;
        if let Some(chat) = self.chat() {
            chat.tool_called(name, false);
        }
        Some(calls::refused(missing))
    }

    /// The answer as the model gets it: whole when it fits, and its first page when it does not. What it
    /// hands over counts now or with its last page.
    fn hand_over(&self, result: CallToolResult, handed: Handed) -> CallToolResult {
        if result.is_error == Some(true) {
            return result;
        }
        let long = match result.content.as_slice() {
            [ContentBlock::Text(text)] if desk::is_long(&text.text) => Some(text.text.clone()),
            _ => None,
        };
        let Some(text) = long else {
            self.received(handed);
            return result;
        };
        if let Some(chat) = self.chat() {
            chat.reading_partly(&handed.labels);
        }
        CallToolResult::success(vec![ContentBlock::text(self.desk.hold(&text, handed))])
    }

    fn received(&self, handed: Handed) {
        if let Some(scope) = self.scope.as_ref().filter(|_| handed.target) {
            scope.read_whole();
        }
        self.desk.deliver(handed.receipts);
        if let Some(chat) = self.chat() {
            chat.reading(handed.labels);
        }
    }

    fn read_more(&self, arguments: rmcp::model::JsonObject) -> CallToolResult {
        if let Some(chat) = self.chat() {
            chat.tool_called(desk::READ_MORE, false);
        }
        match self.desk.more(arguments) {
            Ok(page) => {
                if let Some(handed) = page.whole {
                    self.received(handed);
                }
                CallToolResult::success(vec![ContentBlock::text(page.text)])
            }
            Err(why) => calls::refused(why),
        }
    }

    /// The file of the branch `id`, when `id` names a branch of the open work: nothing outside the
    /// work, no `..`, and no file that is not a branch, is ever named here.
    pub(crate) fn branch_file(&self, work: &Directory, id: &str) -> Option<PathBuf> {
        tree::scan_open(work, &self.kit)
            .iter()
            .any(|node| node.id == id)
            .then(|| work.path().join(id))
    }
}

/// The reads that only a tree that tells a story can answer.
const STORY_READS: [&str; 7] = [
    "list_scenes",
    "read_scene",
    "read_scene_checks",
    "read_timeline",
    "read_setups",
    "read_character_functions",
    "propose_function",
];

/// The tools a run is offered in a tree of this kit, with the one that goes on with a long answer.
/// The run that checks who is in a scene is only made where there are scenes, and keeps its reads.
fn offer(kit: &Kit, mut tools: Vec<Tool>) -> Option<Arc<Vec<Tool>>> {
    let presence = tools.iter().any(|tool| tool.name == "propose_presence");
    if !presence && kit::story(kit).is_none() {
        tools.retain(|tool| !STORY_READS.contains(&tool.name.as_ref()));
    }
    tools.push(desk::definition()?);
    Some(Arc::new(tools))
}

/// Whether a read asks for a file below an `archive` folder, where a bring-in keeps the originals.
fn reads_archive(name: &str, arguments: &rmcp::model::JsonObject) -> bool {
    (name.starts_with("read_") || name.starts_with("list_"))
        && arguments
            .values()
            .filter_map(serde_json::Value::as_str)
            .filter(|value| value.len() <= 300)
            .any(|value| value.split('/').any(|part| part == "archive"))
}

/// Whether a call read the archive: it asked for a file of it, or what it returned comes from one.
fn read_archive(asked: bool, result: &CallToolResult) -> bool {
    asked || returns_archive(result)
}

/// The keys under which a read names the file a piece of what it returns comes from.
const SOURCE_KEYS: [&str; 11] = [
    "id", "path", "file", "source", "resource", "root", "branch", "arcId", "speaker", "target",
    "document",
];
/// The folder a bring-in keeps the originals in, as a read whose items carry only names says it.
pub(crate) const ARCHIVE: &str = "roots/archive";

/// Whether a read returned text it says comes from a file below an `archive` folder, whatever it was
/// asked: a search or a bundle can bring an original of the bring-in without being given its path.
fn returns_archive(result: &CallToolResult) -> bool {
    result.is_error != Some(true)
        && result.content.iter().any(|block| match block {
            ContentBlock::Text(text) => serde_json::from_str::<serde_json::Value>(&text.text)
                .is_ok_and(|value| names_archive(&value)),
            _ => false,
        })
}

/// Whether something in what a read returned says it comes from a file of the archive.
pub(crate) fn names_archive(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(fields) => fields.iter().any(|(key, value)| {
            let source = SOURCE_KEYS.contains(&key.as_str())
                && value.as_str().is_some_and(|path| {
                    path.len() <= 300 && path.split('/').any(|part| part == "archive")
                });
            source || names_archive(value)
        }),
        serde_json::Value::Array(items) => items.iter().any(names_archive),
        _ => false,
    }
}

impl ServerHandler for Vivarium {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(instructions::of(self))
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(self.tools.as_ref().clone()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        self.calls.fetch_add(1, Ordering::AcqRel);
        if let Some(scope) = &self.scope
            && !scope.allows_tools().await
        {
            return Ok(
                CallToolResult::error(vec![ContentBlock::text("the review has stopped")]).into(),
            );
        }
        if let Some(chat) = self.chat()
            && !chat.allows_tools().await
        {
            return Ok(CallToolResult::error(vec![ContentBlock::text(
                "the conversation has stopped",
            )])
            .into());
        }
        let server = self.clone();
        let name = request.name.to_string();
        let called = name.clone();
        let arguments = request.arguments.unwrap_or_default();
        // The tools read the author's files and write through the store: off the async threads.
        let answer = tokio::task::spawn_blocking(move || server.run_tool(&name, arguments)).await;
        if answer
            .as_ref()
            .map_or(true, |result| result.is_error == Some(true))
        {
            assistants::refused(&called);
        }
        Ok(match answer {
            Ok(result) => result,
            Err(error) => CallToolResult::error(vec![ContentBlock::text(format!(
                "the tool could not be run: {error}"
            ))]),
        }
        .into())
    }
}

/// Stop accepting connections and drop open HTTP streams when the work closes.
pub(crate) async fn serve(
    listener: tokio::net::TcpListener,
    stop: CancellationToken,
    token: Arc<str>,
    server: Vivarium,
) {
    let config = StreamableHttpServerConfig::default().enforce_origin_validation();
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    let app = Router::new()
        .nest_service(PATH, service)
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(middleware::from_fn_with_state(token, bearer));
    tokio::select! {
        biased;
        () = stop.cancelled() => {}
        _ = axum::serve(listener, app) => {}
    }
}

/// Refuses every request that does not carry the token of this run.
async fn bearer(State(token): State<Arc<str>>, request: Request, next: Next) -> Response {
    let given = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, token)| token);
    match given {
        Some(given) if same(given.as_bytes(), token.as_bytes()) => next.run(request).await,
        _ => StatusCode::UNAUTHORIZED.into_response(),
    }
}

/// Whether two secrets are the same, in the same time whatever they hold.
fn same(given: &[u8], token: &[u8]) -> bool {
    given.len() == token.len()
        && given
            .iter()
            .zip(token)
            .fold(0_u8, |difference, (left, right)| {
                difference | (left ^ right)
            })
            == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_secrets_are_the_same_only_when_every_byte_is() {
        assert!(same(b"token", b"token"));
        assert!(!same(b"token", b"toke"));
        assert!(!same(b"token", b"tokeN"));
        assert!(!same(b"", b"token"));
    }

    #[test]
    fn a_read_that_returns_an_original_of_the_bring_in_counts_as_reading_the_archive() {
        let said = |text: &str| CallToolResult::success(vec![ContentBlock::text(text)]);
        let found = r#"{"hits":[{"id":"archive/biblia/01-nora.md","quote":"Nora"}]}"#;
        assert!(returns_archive(&said(found)));
        let nested = r#"{"pieces":{"tone":{"path":"tidewater/archive/tono.md"}}}"#;
        assert!(returns_archive(&said(nested)));
        let own = r#"{"hits":[{"id":"roots/characters/nora.md","quote":"archive/ is a word"}]}"#;
        assert!(!returns_archive(&said(own)));
        assert!(!returns_archive(&said("archive/biblia.md")));
        let mut refused = said(found);
        refused.is_error = Some(true);
        assert!(!returns_archive(&refused));
    }
}
