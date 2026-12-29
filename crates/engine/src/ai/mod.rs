//! The MCP server serves the open work and keeps the comments agents propose.

mod agent_tools;
pub(crate) mod canon;
pub(crate) mod catalogue;
pub(crate) mod chat;
pub(crate) mod claude;
pub(crate) mod close;
pub(crate) mod codex;
mod context;
mod desk;
pub(crate) mod draft;
mod faults;
mod fence;
mod graph_tools;
mod instructions;
pub(crate) mod lessons;
mod memory_tools;
pub(crate) mod migration;
mod named;
mod needs;
#[cfg(test)]
mod needs_tests;
pub(crate) mod one_turn;
pub(crate) mod presence;
pub(crate) mod propagate;
mod pulse;
mod ran;
mod record;
pub(crate) use claude::Note;
pub(crate) use ran::Ran;
pub(crate) mod review;
mod search_tools;
mod server;
mod skill_tools;
mod story;
#[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
pub(crate) mod test_agent;
#[cfg(test)]
pub(crate) mod test_runs;
mod tools;
mod version_reads;
pub(crate) mod view_marks;
#[cfg(test)]
pub(crate) use tools::on_reading_again;

use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::thread::{self, JoinHandle};

use tokio_util::sync::CancellationToken;

use crate::comments::{Comment, Proposal};
use crate::error::EngineError;
use crate::{random, store};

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
    stop: CancellationToken,
    thread: Option<JoinHandle<()>>,
    pub(crate) address: SocketAddr,
    pub(crate) token: Arc<str>,
    /// How many tool calls reached the server: what the run said it called must all be in it.
    pub(crate) calls: Arc<AtomicUsize>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub(crate) use server::Vivarium;
pub(crate) use story::Host as StoryHost;

/// Starts the server on a free loopback port with a fresh, in-memory bearer token.
pub(crate) fn start(mut server: Vivarium) -> Option<Running> {
    let calls = Arc::new(AtomicUsize::new(0));
    server.calls = calls.clone();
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
    })
}

fn bind() -> Option<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let address = listener.local_addr().ok()?;
    listener.set_nonblocking(true).ok()?;
    Some((listener, address))
}
