//! The commands the UI calls. Each one validates nothing the engine does not, calls one engine
//! function off the async threads, and maps its error to the one shape the UI switches on.
//!
//! One module per area, each with its own list of commands (the `area!` call at its top), so that
//! two areas never edit the same lines. A new command goes in the list of its area, and `handler`
//! finds the module through that list.

use tauri::State;
use vivarium_engine::{ApiError, ClaudeStatus, CodexStatus, Engine, EngineError, ErrorCode};

type Reply<T> = Result<T, ApiError>;

async fn blocking<T, F>(engine: &State<'_, Engine>, job: F) -> Reply<T>
where
    T: Send + 'static,
    F: FnOnce(Engine) -> Result<T, EngineError> + Send + 'static,
{
    let engine = Engine::clone(engine);
    match tauri::async_runtime::spawn_blocking(move || job(engine)).await {
        Ok(result) => result.map_err(|error| error.to_api()),
        Err(error) => Err(ApiError {
            code: ErrorCode::Io,
            detail: Some(error.to_string()),
        }),
    }
}

/// Whether Claude and Codex are connected now.
pub(super) async fn connections(engine: &Engine) -> (bool, bool) {
    let claude = engine.claude_status().await;
    let codex = engine.codex_connection(false).await;
    (
        matches!(claude, ClaudeStatus::Connected { .. }),
        codex == CodexStatus::Connected,
    )
}

/// Lists the commands of one area: the names `handler` routes to it and the handler that runs them.
macro_rules! area {
    ($($(#[$meta:meta])* $name:ident),* $(,)?) => {
        pub(super) const NAMES: &[&str] = &[$($(#[$meta])* stringify!($name)),*];

        pub(super) fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
            tauri::generate_handler![$($(#[$meta])* $name),*]
        }
    };
}

mod agents;
mod language;
mod library;
mod roots;
mod settings;
mod shell;
mod workspace;

/// Every command the UI may call.
pub(crate) fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    let agents = agents::handler();
    let language = language::handler();
    let library = library::handler();
    let roots = roots::handler();
    let settings = settings::handler();
    let shell = shell::handler();
    let workspace = workspace::handler();
    move |invoke| {
        let name = invoke.message.command();
        if agents::NAMES.contains(&name) {
            agents(invoke)
        } else if language::NAMES.contains(&name) {
            language(invoke)
        } else if library::NAMES.contains(&name) {
            library(invoke)
        } else if roots::NAMES.contains(&name) {
            roots(invoke)
        } else if settings::NAMES.contains(&name) {
            settings(invoke)
        } else if shell::NAMES.contains(&name) {
            shell(invoke)
        } else if workspace::NAMES.contains(&name) {
            workspace(invoke)
        } else {
            false
        }
    }
}
