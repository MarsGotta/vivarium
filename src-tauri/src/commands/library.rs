//! The author space: its works, its settings and how it looks.

use super::{Reply, blocking, failed};
use crate::author_folder;
use crate::mac::{finder, trash};
use tauri::{AppHandle, State};
use vivarium_engine::{
    Appearance, ComeIn, CreatedTree, Engine, FolderOffer, FolderPreview, LayoutSettings,
    LibraryOrder, ModelSettings, NewTreeOptions, PickedFolder, RevealTarget, SpaceChoice,
    SpaceStatus, SpeciesEdit, SpeciesView, TextSettings, TreeDraft, TreeReply, TreeState, WorkView,
};

area! {
    how_tos,
    space_status,
    default_author_folder,
    pick_author_folder,
    preview_space,
    choose_space,
    create_space_here,
    forget_missing_work,
    locate_missing_work,
    library_order,
    set_tree_state,
    archive_tree,
    rename_tree,
    trash_tree,
    restore_trashed_tree,
    folder_offers,
    look_at_folder,
    bring_folder,
    add_tree,
    start_versions,
    decline_versions,
    new_tree_options,
    save_tree_draft,
    discard_tree_draft,
    discuss_tree,
    stop_tree_reply,
    create_tree,
    appearance,
    models,
    text_settings,
    layout_settings,
    recent_blocks,
    space_folder,
    keeps_versions,
    change_space,
    open_work_id,
    reveal_in_finder,
    open_in_default_app,
    species,
    set_species,
    open_work,
    close_work,
}

/// The views whose explanation the author has already seen; `seen` adds one and `again` takes one back.
#[tauri::command]
async fn how_tos(
    engine: State<'_, Engine>,
    seen: Option<String>,
    again: Option<String>,
) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| {
        engine.how_tos(seen.as_deref(), again.as_deref())
    })
    .await
}

#[tauri::command]
async fn space_status(engine: State<'_, Engine>) -> Reply<SpaceStatus> {
    blocking(&engine, |engine| Ok(engine.space_status())).await
}

#[tauri::command]
fn default_author_folder(app: AppHandle) -> Option<String> {
    use tauri::Manager;
    app.path()
        .document_dir()
        .ok()
        .and_then(|path| path.into_os_string().into_string().ok())
}

#[tauri::command]
async fn pick_author_folder(app: AppHandle) -> Reply<Option<String>> {
    author_folder::pick(&app).await.map_err(failed)
}

#[tauri::command]
async fn preview_space(engine: State<'_, Engine>, folder: String) -> Reply<FolderPreview> {
    blocking(&engine, move |engine| engine.preview_space(&folder)).await
}

#[tauri::command]
async fn choose_space(engine: State<'_, Engine>, choice: SpaceChoice) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.choose_space(choice)).await
}

/// Makes the plain folder the app was opened on an author space, once the author allowed it.
#[tauri::command]
async fn create_space_here(engine: State<'_, Engine>) -> Reply<SpaceStatus> {
    blocking(&engine, |engine| engine.create_space_here()).await
}

#[tauri::command]
async fn forget_missing_work(engine: State<'_, Engine>, id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.forget_missing_work(&id);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn locate_missing_work(engine: State<'_, Engine>, id: String, folder: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.locate_missing_work(&id, &folder)
    })
    .await
}

/// How the library is ordered, or what it is changed to.
#[tauri::command]
async fn library_order(
    engine: State<'_, Engine>,
    next: Option<LibraryOrder>,
) -> Reply<LibraryOrder> {
    blocking(&engine, move |engine| engine.library_order(next)).await
}

/// Writes what the author says a tree is at.
#[tauri::command]
async fn set_tree_state(
    engine: State<'_, Engine>,
    id: String,
    state: Option<TreeState>,
) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.set_tree_state(&id, state)).await
}

/// Puts a tree away, or takes it back to the library.
#[tauri::command]
async fn archive_tree(
    engine: State<'_, Engine>,
    id: String,
    archived: bool,
    on: Option<String>,
) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| {
        engine.archive_tree(&id, archived, on.as_deref())
    })
    .await
}

#[tauri::command]
async fn rename_tree(engine: State<'_, Engine>, id: String, name: String) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.rename_tree(&id, &name)).await
}

/// Sends a tree's whole folder to the Mac's Trash, once the author confirmed it.
#[tauri::command]
async fn trash_tree(engine: State<'_, Engine>, id: String) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.trash_tree(&id)).await
}

/// Brings back the tree sent to the Trash last.
#[tauri::command]
async fn restore_trashed_tree(engine: State<'_, Engine>) -> Reply<SpaceStatus> {
    blocking(&engine, |engine| engine.restore_trashed_tree()).await
}

/// The folders of the space that are not in the library.
#[tauri::command]
async fn folder_offers(engine: State<'_, Engine>) -> Reply<Vec<FolderOffer>> {
    blocking(&engine, |engine| engine.folder_offers()).await
}

/// What a folder picked anywhere on the computer is, and what the Finder calls the place it is in.
#[tauri::command]
async fn look_at_folder(engine: State<'_, Engine>, folder: String) -> Reply<PickedFolder> {
    blocking(&engine, move |engine| {
        let mut picked = engine.look_at_folder(&folder)?;
        picked.place = trash::called(&picked.place);
        Ok(picked)
    })
    .await
}

/// Brings a folder from somewhere else on the computer into the space.
#[tauri::command]
async fn bring_folder(
    engine: State<'_, Engine>,
    folder: String,
    how: ComeIn,
) -> Reply<FolderOffer> {
    blocking(&engine, move |engine| engine.bring_folder(&folder, how)).await
}

/// Adds to the library a folder of the space that is a tree already.
#[tauri::command]
async fn add_tree(engine: State<'_, Engine>, folder: String) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.add_tree(&folder)).await
}

/// Starts keeping versions of the space, after the author pressed «Permitir».
#[tauri::command]
async fn start_versions(engine: State<'_, Engine>) -> Reply<SpaceStatus> {
    blocking(&engine, |engine| engine.start_versions()).await
}

/// Records the author's «Ahora no» to keeping versions.
#[tauri::command]
async fn decline_versions(engine: State<'_, Engine>) -> Reply<SpaceStatus> {
    blocking(&engine, |engine| engine.decline_versions()).await
}

#[tauri::command]
async fn new_tree_options(engine: State<'_, Engine>) -> Reply<NewTreeOptions> {
    blocking(&engine, |engine| engine.new_tree_options()).await
}

#[tauri::command]
async fn save_tree_draft(engine: State<'_, Engine>, draft: TreeDraft) -> Reply<()> {
    blocking(&engine, move |engine| engine.save_tree_draft(&draft)).await
}

#[tauri::command]
async fn discard_tree_draft(engine: State<'_, Engine>, id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.discard_tree_draft(&id)).await
}

#[tauri::command]
async fn discuss_tree(
    engine: State<'_, Engine>,
    draft: TreeDraft,
    question: String,
) -> Reply<TreeReply> {
    engine
        .discuss_tree(draft, question)
        .await
        .map_err(|error| error.to_api())
}

#[tauri::command]
fn stop_tree_reply(engine: State<'_, Engine>) {
    engine.stop_tree_reply();
}

#[tauri::command]
async fn create_tree(engine: State<'_, Engine>, draft: TreeDraft) -> Reply<CreatedTree> {
    blocking(&engine, move |engine| engine.create_tree(&draft)).await
}

/// The appearance the space is shown in, or the one it is changed to.
#[tauri::command]
async fn appearance(engine: State<'_, Engine>, next: Option<Appearance>) -> Reply<Appearance> {
    blocking(&engine, move |engine| engine.appearance(next)).await
}

/// The model of each task, in the work that is open if there is one, and the models that are connected now.
#[tauri::command]
async fn models(engine: State<'_, Engine>, work_id: Option<String>) -> Reply<ModelSettings> {
    let connected = engine.connected_assistants().await;
    blocking(&engine, move |engine| {
        engine.models(work_id.as_deref(), connected.claude, connected.codex)
    })
    .await
}

/// How the text looks, or what it is changed to.
#[tauri::command]
async fn text_settings(
    engine: State<'_, Engine>,
    next: Option<TextSettings>,
) -> Reply<TextSettings> {
    blocking(&engine, move |engine| engine.text_settings(next)).await
}

/// The widths of the workspace's side columns, or what they are changed to.
#[tauri::command]
async fn layout_settings(
    engine: State<'_, Engine>,
    next: Option<LayoutSettings>,
) -> Reply<LayoutSettings> {
    blocking(&engine, move |engine| engine.layout_settings(next)).await
}

/// The blocks the author inserted last, the newest first; `used` is the one they have just inserted.
#[tauri::command]
async fn recent_blocks(engine: State<'_, Engine>, used: Option<String>) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| engine.recent_blocks(used)).await
}

/// The folder of the author space.
#[tauri::command]
async fn space_folder(engine: State<'_, Engine>) -> Reply<String> {
    blocking(&engine, |engine| engine.space_folder()).await
}

/// Whether the author space keeps versions.
#[tauri::command]
async fn keeps_versions(engine: State<'_, Engine>) -> Reply<bool> {
    blocking(&engine, |engine| engine.keeps_versions()).await
}

/// Opens another folder, which the author picked, as the author space. Nothing is moved.
#[tauri::command]
async fn change_space(engine: State<'_, Engine>, folder: String) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.change_space(&folder)).await
}

/// The work open in the main window, if one is, for the sections of Settings that are about one work.
#[tauri::command]
async fn open_work_id(engine: State<'_, Engine>) -> Reply<Option<String>> {
    blocking(&engine, |engine| Ok(engine.open_work_id())).await
}

/// Shows a file or folder of the space in the Finder. The engine resolves the target to its path.
#[tauri::command]
async fn reveal_in_finder(engine: State<'_, Engine>, target: RevealTarget) -> Reply<()> {
    blocking(&engine, move |engine| {
        finder::reveal(&engine.reveal_path(&target)?)
    })
    .await
}

/// Opens a file of the space in the program the Mac assigns to it.
#[tauri::command]
async fn open_in_default_app(engine: State<'_, Engine>, target: RevealTarget) -> Reply<()> {
    blocking(&engine, move |engine| {
        finder::open(&engine.openable_path(&target)?)
    })
    .await
}

/// What the work's species decides.
#[tauri::command]
async fn species(engine: State<'_, Engine>, work_id: String) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.species(&work_id)).await
}

/// Changes settings of the tree.
#[tauri::command]
async fn set_species(
    engine: State<'_, Engine>,
    work_id: String,
    edit: SpeciesEdit,
) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.set_species(&work_id, &edit)).await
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
