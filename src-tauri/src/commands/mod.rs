//! The commands the UI calls. Each one validates nothing the engine does not, calls one engine
//! function off the async threads, and maps its error to the one shape the UI switches on.
//!
//! One module for each domain of the engine, with the list of its commands (the `area!` call at its top). A new command goes in
//! the list of its domain, and `handler` finds the module through that list.

use tauri::State;
use vivarium_engine::{ApiError, Engine, EngineError, ErrorCode};

type Reply<T> = Result<T, ApiError>;

/// What macOS, the window or another program could not do, in the shape the UI switches on.
fn failed(error: impl ToString) -> ApiError {
    ApiError {
        code: ErrorCode::Io,
        detail: Some(error.to_string()),
    }
}

/// Does `job` off the async threads, for what waits on the disk, the network or another program.
async fn off_thread<T, F>(job: F) -> Reply<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, EngineError> + Send + 'static,
{
    match tauri::async_runtime::spawn_blocking(job).await {
        Ok(result) => result.map_err(|error| error.to_api()),
        Err(error) => Err(failed(error)),
    }
}

/// The same with the engine, which is what almost every command asks.
async fn blocking<T, F>(engine: &State<'_, Engine>, job: F) -> Reply<T>
where
    T: Send + 'static,
    F: FnOnce(Engine) -> Result<T, EngineError> + Send + 'static,
{
    let engine = Engine::clone(engine);
    off_thread(move || job(engine)).await
}

/// The commands of one domain: their names and what runs them.
struct Area {
    names: &'static [&'static str],
    run: Box<dyn Fn(tauri::ipc::Invoke) -> bool + Send + Sync>,
}

/// Lists the commands of one area, for `handler` to find them by their name.
macro_rules! area {
    ($($(#[$meta:meta])* $name:ident),* $(,)?) => {
        pub(super) fn area() -> super::Area {
            super::Area {
                names: &[$($(#[$meta])* stringify!($name)),*],
                run: Box::new(tauri::generate_handler![$($(#[$meta])* $name),*]),
            }
        }
    };
}

mod bring_in;
mod cloud;
mod documents;
mod language;
mod library;
mod material;
mod notebook;
mod phone;
mod publishing;
mod roots;
mod search;
mod shell;
mod story;
mod team;
mod tree;
mod voice;
mod writing;

#[cfg(test)]
mod interface;
#[cfg(test)]
mod proposable;

/// The areas the app has, each with its commands.
fn areas() -> [Area; 17] {
    [
        bring_in::area(),
        cloud::area(),
        documents::area(),
        language::area(),
        library::area(),
        material::area(),
        notebook::area(),
        phone::area(),
        publishing::area(),
        roots::area(),
        search::area(),
        shell::area(),
        story::area(),
        team::area(),
        tree::area(),
        voice::area(),
        writing::area(),
    ]
}

/// The names the app answers, without those only a debug build has: what the tests of the commands walk.
#[cfg(test)]
fn names() -> std::collections::BTreeSet<&'static str> {
    areas()
        .iter()
        .flat_map(|area| area.names)
        .copied()
        .filter(|name| !name.starts_with("debug_"))
        .collect()
}

/// Every command the UI may call.
pub(crate) fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    let areas = areas();
    move |invoke| {
        let name = invoke.message.command();
        let area = areas.iter().find(|area| area.names.contains(&name));
        area.is_some_and(|area| (area.run)(invoke))
    }
}
