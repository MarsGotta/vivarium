//! The copy in the cloud.

use super::{Reply, blocking, off_thread};
use crate::mac::device;
use tauri::State;
use vivarium_engine::{
    CloudAnswer, CloudChangeDetail, CloudConnect, CloudDay, CloudDeletedTree, CloudFile,
    CloudOutcome, CloudStatus, Engine, GithubCopies, GithubCreate, GithubPage, GithubSignIn,
};

area! {
    cloud_device_name,
    cloud_status,
    connect_cloud,
    find_cloud_copy,
    bring_cloud_space,
    stop_bringing,
    catch_up_cloud,
    disconnect_cloud,
    answer_cloud_question,
    undo_cloud_answer,
    cloud_changes,
    cloud_change,
    cloud_deleted_trees,
    recover_tree,
    cloud_would_lose,
    move_space_out_of_icloud,
    github_sign_in,
    start_github_sign_in,
    cancel_github_sign_in,
    open_github_page,
    create_github_copy,
    github_copies,
}

/// What this device is called, as the others show it.
#[tauri::command]
async fn cloud_device_name() -> Reply<String> {
    off_thread(|| Ok(device::name())).await
}

#[tauri::command]
async fn cloud_status(engine: State<'_, Engine>) -> Reply<CloudStatus> {
    blocking(&engine, |engine| Ok(engine.cloud_status())).await
}

#[tauri::command]
async fn connect_cloud(engine: State<'_, Engine>, request: CloudConnect) -> Reply<CloudOutcome> {
    blocking(&engine, move |engine| engine.connect_cloud(&request)).await
}

#[tauri::command]
async fn find_cloud_copy(engine: State<'_, Engine>, request: CloudConnect) -> Reply<CloudOutcome> {
    blocking(&engine, move |engine| Ok(engine.find_cloud_copy(&request))).await
}

#[tauri::command]
async fn bring_cloud_space(
    engine: State<'_, Engine>,
    request: CloudConnect,
) -> Reply<CloudOutcome> {
    blocking(
        &engine,
        move |engine| Ok(engine.bring_cloud_space(&request)),
    )
    .await
}

/// «Parar»: the download of a space ends and waits.
#[tauri::command]
async fn stop_bringing(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.stop_bringing();
        Ok(())
    })
    .await
}

/// «Poner al día». It goes on in the background.
#[tauri::command]
async fn catch_up_cloud(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.catch_up_cloud();
        Ok(())
    })
    .await
}

#[tauri::command]
async fn disconnect_cloud(engine: State<'_, Engine>) -> Reply<CloudStatus> {
    blocking(&engine, |engine| engine.disconnect_cloud()).await
}

#[tauri::command]
async fn answer_cloud_question(
    engine: State<'_, Engine>,
    id: String,
    answer: CloudAnswer,
) -> Reply<CloudStatus> {
    blocking(&engine, move |engine| {
        engine.answer_cloud_question(&id, answer)
    })
    .await
}

/// «Deshacer» on the notice of her answer: the text and the question are back.
#[tauri::command]
async fn undo_cloud_answer(engine: State<'_, Engine>, id: String) -> Reply<CloudStatus> {
    blocking(&engine, move |engine| engine.undo_cloud_answer(&id)).await
}

#[tauri::command]
async fn cloud_changes(engine: State<'_, Engine>) -> Reply<Vec<CloudDay>> {
    blocking(&engine, |engine| engine.cloud_changes()).await
}

#[tauri::command]
async fn cloud_change(
    engine: State<'_, Engine>,
    id: String,
    path: String,
) -> Reply<CloudChangeDetail> {
    blocking(&engine, move |engine| engine.cloud_change(&id, &path)).await
}

#[tauri::command]
async fn cloud_deleted_trees(engine: State<'_, Engine>) -> Reply<Vec<CloudDeletedTree>> {
    blocking(&engine, |engine| engine.cloud_deleted_trees()).await
}

#[tauri::command]
async fn recover_tree(engine: State<'_, Engine>, folder: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.recover_tree(&folder)).await
}

#[tauri::command]
async fn cloud_would_lose(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<CloudFile>> {
    blocking(&engine, move |engine| engine.cloud_would_lose(&work_id)).await
}

#[tauri::command]
async fn move_space_out_of_icloud(engine: State<'_, Engine>, destination: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.move_space_out_of_icloud(&destination)
    })
    .await
}

/// Where the sign-in of GitHub is, or that GitHub cannot be used.
#[tauri::command]
fn github_sign_in(engine: State<'_, Engine>) -> GithubSignIn {
    engine.github_sign_in()
}

/// Asks for a code. What becomes of it comes in the `github-sign-in` event.
#[tauri::command]
async fn start_github_sign_in(engine: State<'_, Engine>) -> Reply<GithubSignIn> {
    blocking(&engine, |engine| Ok(engine.start_github_sign_in())).await
}

#[tauri::command]
fn cancel_github_sign_in(engine: State<'_, Engine>) -> GithubSignIn {
    engine.cancel_github_sign_in()
}

/// Opens one of GitHub's pages in the browser. The address is the engine's, never the window's.
#[tauri::command]
async fn open_github_page(engine: State<'_, Engine>, page: GithubPage) -> Reply<()> {
    blocking(&engine, move |engine| match engine.github_page(page) {
        Some(address) => crate::mac::finder::url(&address),
        None => Ok(()),
    })
    .await
}

#[tauri::command]
async fn create_github_copy(
    engine: State<'_, Engine>,
    request: GithubCreate,
) -> Reply<CloudOutcome> {
    blocking(&engine, move |engine| engine.create_github_copy(&request)).await
}

#[tauri::command]
async fn github_copies(engine: State<'_, Engine>) -> Reply<GithubCopies> {
    blocking(&engine, |engine| Ok(engine.github_copies())).await
}
