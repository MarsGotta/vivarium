//! The MCP server serves the open work and keeps the comments agents propose.

mod server;
#[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
mod test_agent;
mod tools;

use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use tokio_util::sync::CancellationToken;

use crate::comments::{Comment, Proposal};
use crate::error::EngineError;
use crate::{random, store};

/// The moment it is, as the app's clock gives it: the engine never asks for the time itself.
pub(crate) type Now = Arc<dyn Fn() -> String + Send + Sync>;
pub(crate) type CommentWriter = Arc<
    dyn Fn(&store::Directory, &Path, &Proposal<'_>) -> Result<Comment, EngineError> + Send + Sync,
>;

/// A listener bound to a single work. Its credentials live in the server thread.
pub(crate) struct Running {
    stop: CancellationToken,
    thread: Option<JoinHandle<()>>,
    #[cfg(test)]
    pub(crate) address: SocketAddr,
    #[cfg(test)]
    pub(crate) token: Arc<str>,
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

/// Starts the server on a free loopback port with a fresh, in-memory bearer token.
pub(crate) fn start(server: Vivarium) -> Option<Running> {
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
        .spawn(move || runtime.block_on(server::serve(listener, cancellation, bearer, server)))
        .ok()?;
    #[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
    test_agent::launch(address, &token);
    let _ = address;
    Some(Running {
        stop,
        thread: Some(thread),
        #[cfg(test)]
        address,
        #[cfg(test)]
        token,
    })
}

fn bind() -> Option<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let address = listener.local_addr().ok()?;
    listener.set_nonblocking(true).ok()?;
    Some((listener, address))
}
