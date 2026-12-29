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

mod additions;
mod agents;
mod canon;
mod cloud;
mod decisions;
mod documents;
mod hub;
mod language;
mod library;
mod material;
mod media;
mod publication;
mod root_page;
mod roots;
mod scenes;
mod search;
mod settings;
mod shell;
mod story;
mod templates;
mod view_marks;
mod workspace;

/// Whether `name` is a command of the areas `first_areas` runs.
fn is_first(name: &str) -> bool {
    additions::NAMES.contains(&name)
        || agents::NAMES.contains(&name)
        || canon::NAMES.contains(&name)
        || decisions::NAMES.contains(&name)
        || documents::NAMES.contains(&name)
        || hub::NAMES.contains(&name)
        || language::NAMES.contains(&name)
        || library::NAMES.contains(&name)
        || media::NAMES.contains(&name)
}

/// Runs the commands of the first areas.
fn first_areas() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    let additions = additions::handler();
    let agents = agents::handler();
    let canon = canon::handler();
    let decisions = decisions::handler();
    let documents = documents::handler();
    let hub = hub::handler();
    let language = language::handler();
    let library = library::handler();
    let media = media::handler();
    move |invoke| {
        let name = invoke.message.command();
        if additions::NAMES.contains(&name) {
            additions(invoke)
        } else if agents::NAMES.contains(&name) {
            agents(invoke)
        } else if canon::NAMES.contains(&name) {
            canon(invoke)
        } else if decisions::NAMES.contains(&name) {
            decisions(invoke)
        } else if documents::NAMES.contains(&name) {
            documents(invoke)
        } else if hub::NAMES.contains(&name) {
            hub(invoke)
        } else if language::NAMES.contains(&name) {
            language(invoke)
        } else if library::NAMES.contains(&name) {
            library(invoke)
        } else if media::NAMES.contains(&name) {
            media(invoke)
        } else {
            false
        }
    }
}

/// Runs the commands of the last areas.
fn last_areas() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    let publication = publication::handler();
    let roots = roots::handler();
    let scenes = scenes::handler();
    let search = search::handler();
    let settings = settings::handler();
    let shell = shell::handler();
    let story = story::handler();
    let view_marks = view_marks::handler();
    let newest = newest_areas();
    move |invoke| {
        let name = invoke.message.command();
        if publication::NAMES.contains(&name) {
            publication(invoke)
        } else if roots::NAMES.contains(&name) {
            roots(invoke)
        } else if scenes::NAMES.contains(&name) {
            scenes(invoke)
        } else if search::NAMES.contains(&name) {
            search(invoke)
        } else if settings::NAMES.contains(&name) {
            settings(invoke)
        } else if shell::NAMES.contains(&name) {
            shell(invoke)
        } else if story::NAMES.contains(&name) {
            story(invoke)
        } else if view_marks::NAMES.contains(&name) {
            view_marks(invoke)
        } else {
            newest(invoke)
        }
    }
}

/// Runs the commands of the areas added after those.
fn newest_areas() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    let material = material::handler();
    let templates = templates::handler();
    let page = root_page::handler();
    let workspace = workspace::handler();
    move |invoke| {
        let name = invoke.message.command();
        if material::NAMES.contains(&name) {
            material(invoke)
        } else if templates::NAMES.contains(&name) {
            templates(invoke)
        } else if root_page::NAMES.contains(&name) {
            page(invoke)
        } else if workspace::NAMES.contains(&name) {
            workspace(invoke)
        } else {
            false
        }
    }
}

/// Every command the UI may call.
pub(crate) fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    let first = first_areas();
    let last = last_areas();
    let cloud = cloud::handler();
    move |invoke| {
        if cloud::NAMES.contains(&invoke.message.command()) {
            cloud(invoke)
        } else if is_first(invoke.message.command()) {
            first(invoke)
        } else {
            last(invoke)
        }
    }
}
