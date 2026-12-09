//! The commands the UI calls. Each one validates nothing the engine does not, calls one engine
//! function off the async threads, and maps its error to the one shape the UI switches on.

use tauri::{AppHandle, Manager, State};
use vivarium_engine::{
    AddOption, AddedBranch, ApiError, BlockEdit, BranchView, Engine, EngineError, ErrorCode,
    SaveReceipt, SpaceStatus, WorkView,
};

use crate::shell::{self, Closing};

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

#[tauri::command]
async fn space_status(engine: State<'_, Engine>) -> Reply<SpaceStatus> {
    blocking(&engine, |engine| Ok(engine.space_status())).await
}

#[tauri::command]
async fn choose_space(
    app: AppHandle,
    engine: State<'_, Engine>,
    prompt: String,
) -> Reply<SpaceStatus> {
    let settings = app.path().app_config_dir().map_err(|error| ApiError {
        code: ErrorCode::Io,
        detail: Some(error.to_string()),
    })?;
    blocking(&engine, move |engine| {
        Ok(match shell::choose_folder(&prompt) {
            Some(folder) => engine.choose_space(&folder, &settings),
            None => engine.space_status(),
        })
    })
    .await
}

#[tauri::command]
async fn open_work(engine: State<'_, Engine>, work_id: String) -> Reply<WorkView> {
    blocking(&engine, move |engine| engine.open_work(&work_id)).await
}

#[tauri::command]
async fn close_work(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.close_work();
        Ok(())
    })
    .await
}

#[tauri::command]
async fn open_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<BranchView> {
    blocking(&engine, move |engine| {
        engine.open_branch(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn peek_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<BranchView> {
    blocking(&engine, move |engine| {
        engine.peek_branch(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn save_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    blocks: Vec<BlockEdit>,
    base: Option<String>,
) -> Reply<SaveReceipt> {
    blocking(&engine, move |engine| {
        engine.save_branch(&work_id, &branch_id, blocks, base.as_deref())
    })
    .await
}

#[tauri::command]
async fn add_options(
    engine: State<'_, Engine>,
    work_id: String,
    around_id: Option<String>,
) -> Reply<Vec<AddOption>> {
    blocking(&engine, move |engine| {
        engine.add_options(&work_id, around_id.as_deref())
    })
    .await
}

#[tauri::command]
async fn add_branch(
    engine: State<'_, Engine>,
    work_id: String,
    parent_id: Option<String>,
    level: String,
) -> Reply<AddedBranch> {
    blocking(&engine, move |engine| {
        engine.add_branch(&work_id, parent_id.as_deref(), &level)
    })
    .await
}

/// The UI has saved what the author typed, or had nothing to save: the app may close now.
#[tauri::command]
fn confirm_close(app: AppHandle, closing: State<'_, Closing>) {
    closing.allow();
    app.exit(0);
}

/// Every command the UI may call.
pub(crate) fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        space_status,
        choose_space,
        confirm_close,
        open_work,
        close_work,
        open_branch,
        peek_branch,
        save_branch,
        add_options,
        add_branch
    ]
}
