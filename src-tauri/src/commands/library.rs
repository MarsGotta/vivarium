//! The library, the entry into a space and the migration of an existing folder.

use super::{Reply, blocking};
use crate::{author_folder, trash};
use tauri::{AppHandle, State};
use vivarium_engine::{
    BibleKind, ComeIn, ConflictChoice, ConflictTexts, CreatedTree, Engine, EngineError,
    FileDecision, FolderOffer, FolderPreview, GroupDecision, GroupKind, LibraryOrder, Migration,
    MigrationOffer, MigrationProblem, NewTreeOptions, PickedFolder, ReviewStage, SpaceChoice,
    SpacePlan, SpaceStatus, TreeDraft, TreeReply, TreeState,
};

area! {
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
    create_tree,
    migration_offers,
    migration,
    run_migration_proposal,
    decide_migration_group,
    correct_migration_item,
    decide_migration_file,
    decide_migration_conflict,
    set_migration_kind,
    set_migration_published,
    set_migration_title,
    migration_conflict_texts,
    apply_migration,
    undo_migration,
    space_plan,
    set_space_name,
    set_work_kit,
    set_work_title,
    set_work_included,
    decide_duplicate,
    bring_in_space,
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
    author_folder::pick(&app)
        .await
        .map_err(|error| EngineError::Io(error.to_string()).to_api())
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
    blocking(&engine, move |engine| engine.trash_tree(&id, trash::send)).await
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
async fn create_tree(engine: State<'_, Engine>, draft: TreeDraft) -> Reply<CreatedTree> {
    blocking(&engine, move |engine| engine.create_tree(&draft)).await
}

#[tauri::command]
async fn migration_offers(engine: State<'_, Engine>) -> Reply<Vec<MigrationOffer>> {
    blocking(&engine, |engine| Ok(engine.migration_offers())).await
}

#[tauri::command]
async fn migration(engine: State<'_, Engine>, folder: String) -> Reply<Migration> {
    blocking(&engine, move |engine| engine.migration(&folder)).await
}

#[tauri::command]
async fn run_migration_proposal(engine: State<'_, Engine>, folder: String) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.run_migration_proposal(&folder)
    })
    .await
}

#[tauri::command]
async fn decide_migration_group(
    engine: State<'_, Engine>,
    folder: String,
    kind: GroupKind,
    decision: GroupDecision,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_migration_group(&folder, kind, decision)
    })
    .await
}

#[tauri::command]
async fn correct_migration_item(
    engine: State<'_, Engine>,
    folder: String,
    id: String,
    name: String,
    label: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.correct_migration_item(&folder, &id, &name, label)
    })
    .await
}

/// Says what happens to a file that cannot be read; `None` takes the decision back.
#[tauri::command]
async fn decide_migration_file(
    engine: State<'_, Engine>,
    folder: String,
    path: String,
    decision: Option<FileDecision>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_migration_file(&folder, &path, decision)
    })
    .await
}

/// Says what happens to a file that is already in the tree; `None` takes the decision back.
#[tauri::command]
async fn decide_migration_conflict(
    engine: State<'_, Engine>,
    folder: String,
    path: String,
    choice: Option<ConflictChoice>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_migration_conflict(&folder, &path, choice)
    })
    .await
}

/// Says what a file of the bible, a section of a cast or a type of graph notes becomes.
#[tauri::command]
async fn set_migration_kind(
    engine: State<'_, Engine>,
    folder: String,
    id: String,
    kind: BibleKind,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_migration_kind(&folder, &id, kind)
    })
    .await
}

/// Says the day a branch was published; an empty day says it is a draft, and none takes the word back.
#[tauri::command]
async fn set_migration_published(
    engine: State<'_, Engine>,
    folder: String,
    id: String,
    day: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        let said = day.map(|day| (!day.trim().is_empty()).then_some(day));
        engine.set_migration_published(&folder, &id, said)
    })
    .await
}

/// Names the work.
#[tauri::command]
async fn set_migration_title(
    engine: State<'_, Engine>,
    folder: String,
    title: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_migration_title(&folder, &title)
    })
    .await
}

/// The file in the tree and what the conversion would make in its place.
#[tauri::command]
async fn migration_conflict_texts(
    engine: State<'_, Engine>,
    folder: String,
    path: String,
) -> Reply<ConflictTexts> {
    blocking(&engine, move |engine| {
        engine.migration_conflict_texts(&folder, &path)
    })
    .await
}

#[tauri::command]
async fn apply_migration(
    engine: State<'_, Engine>,
    folder: String,
) -> Reply<Option<MigrationProblem>> {
    blocking(&engine, move |engine| engine.apply_migration(&folder)).await
}

#[tauri::command]
async fn undo_migration(engine: State<'_, Engine>, folder: String) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| engine.undo_migration(&folder)).await
}

/// What the whole space holds that can be brought in, and what the author is asked before it is.
#[tauri::command]
async fn space_plan(engine: State<'_, Engine>) -> Reply<SpacePlan> {
    blocking(&engine, |engine| engine.space_plan()).await
}

#[tauri::command]
async fn set_space_name(engine: State<'_, Engine>, name: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.set_space_name(&name)).await
}

#[tauri::command]
async fn set_work_kit(engine: State<'_, Engine>, source: String, kit: Option<String>) -> Reply<()> {
    blocking(&engine, move |engine| engine.set_work_kit(&source, kit)).await
}

#[tauri::command]
async fn set_work_title(engine: State<'_, Engine>, source: String, title: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_work_title(&source, &title)
    })
    .await
}

#[tauri::command]
async fn set_work_included(
    engine: State<'_, Engine>,
    source: String,
    included: Option<bool>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_work_included(&source, included)
    })
    .await
}

#[tauri::command]
async fn decide_duplicate(
    engine: State<'_, Engine>,
    first: String,
    second: String,
    decision: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_duplicate(&first, &second, decision)
    })
    .await
}

/// Applies the plan of the space: its name and the works made of texts.
#[tauri::command]
async fn bring_in_space(engine: State<'_, Engine>) -> Reply<Option<MigrationProblem>> {
    blocking(&engine, |engine| engine.bring_in_space()).await
}
