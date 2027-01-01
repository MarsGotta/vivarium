//! The MCP server the assistants reach Vivarium through: it serves the open work, answers their reads and
//! keeps the comments and proposals they make.

mod calls;
mod context;
mod desk;
mod fence;
mod graph_tools;
mod instructions;
mod memory_reads;
mod memory_tools;
mod named;
mod needs;
#[cfg(test)]
mod needs_tests;
mod search_tools;
mod server;
mod skill_tools;
mod story;
#[cfg(test)]
mod test_runs;
mod version_reads;

pub(crate) use calls::{
    ProposeComment, answer, for_canon, for_close, for_lessons, for_migration, for_presence,
    for_propagation, keep_consistency, parse, read_tool, refused, schema,
};
#[cfg(test)]
pub(crate) use calls::{all as all_tools, on_reading_again};
pub(crate) use context::{Briefing, gather};
pub(crate) use desk::{Desk, Receipt};
pub(crate) use fence::fenced;
pub(crate) use named::{Kind, only as only_named};
pub(crate) use needs::{the_file, the_read};
pub(crate) use server::{PATH, Vivarium};
pub(crate) use story::{Host as StoryHost, open_thread_lines};
#[cfg(test)]
pub(crate) use test_runs::{Made as MadeRun, all as every_run, prompts as run_prompts};

use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::thread::{self, JoinHandle};

use rmcp::model::Tool;
use tokio_util::sync::CancellationToken;

use crate::base::error::EngineError;
use crate::base::random;
use crate::store;
use crate::team::review;
use crate::writing::comments::{Comment, Proposal};

/// The moment it is, as the app's clock gives it: the engine never asks for the time itself.
pub(crate) type Now = Arc<dyn Fn() -> String + Send + Sync>;
pub(crate) type CommentWriter = Arc<
    dyn Fn(
            &store::Directory,
            &Path,
            &[Proposal<'_>],
            Option<&review::Scope>,
        ) -> Result<Vec<Comment>, EngineError>
        + Send
        + Sync,
>;

/// A listener bound to a single work. Its address and bearer token stay in memory.
pub(crate) struct Running {
    pub(crate) stop: CancellationToken,
    pub(crate) thread: Option<JoinHandle<()>>,
    pub(crate) address: SocketAddr,
    pub(crate) token: Arc<str>,
    /// How many tool calls reached the server: what the run said it called must all be in it.
    pub(crate) calls: Arc<AtomicUsize>,
    /// What the run was offered.
    pub(crate) tools: Arc<Vec<Tool>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Starts the server on a free loopback port with a fresh, in-memory bearer token.
pub(crate) fn start(mut server: Vivarium) -> Option<Running> {
    let calls = Arc::new(AtomicUsize::new(0));
    server.calls = calls.clone();
    let tools = server.tools.clone();
    let (listener, address) = bind()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    let listener = {
        let _entered = runtime.enter();
        tokio::net::TcpListener::from_std(listener).ok()?
    };
    let token: Arc<str> = random::token().ok()?.into();
    let stop = CancellationToken::new();
    let cancellation = stop.clone();
    let bearer = token.clone();
    let thread = thread::Builder::new()
        .name("vivarium-mcp".to_owned())
        .spawn(move || {
            runtime.block_on(server::serve(
                listener,
                cancellation.clone(),
                bearer,
                server,
            ));
            cancellation.cancel();
        })
        .ok()?;
    Some(Running {
        stop,
        thread: Some(thread),
        address,
        token,
        calls,
        tools,
    })
}

fn bind() -> Option<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let address = listener.local_addr().ok()?;
    listener.set_nonblocking(true).ok()?;
    Some((listener, address))
}
