//! The commands the UI calls. Each one validates nothing the engine does not, calls one engine
//! function off the async threads, and maps its error to the one shape the UI switches on.

use tauri::{AppHandle, State};
use vivarium_engine::{
    AddOption, AddedBranch, ApiError, Appearance, BlockEdit, BranchMove, BranchView, ChatAction,
    ChatRequest, ClaudeStatus, CloseDecision, CodexStatus, CommentAction, CommentCard,
    CommentEditState, CommentPlacement, CommentReceipt, Conversation, CopyReceipt, CreatedTree,
    CycleClose, DictationModel, DiscussionRequest, DraftAction, DraftState, Engine, EngineError,
    ErrorCode, FolderPreview, GroupDecision, GroupKind, ListenSettings, MapView, Migration,
    MigrationOffer, MigrationProblem, Model, ModelSettings, MovedBranch, NewTreeOptions,
    NormReport, PlannedReceipt, Preparation, PublishInfo, PublishReceipt, Resume, ReviewSelection,
    ReviewStage, RootCatalogue, RootEdits, RootView, SaveReceipt, SpaceChoice, SpaceStatus,
    SpeechControl, SpeechVoice, SpellingCheck, SpellingEdit, SpellingParagraph, SpellingSettings,
    Task, TextSettings, TreeDraft, TreeReply, VersionList, VersionText, VoicePart, VoiceView,
    WorkView,
};

use crate::{
    author_folder, clipboard, clock,
    dictation::Dictation,
    shell::{self, Closing},
    speech, spelling,
};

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
async fn open_work(engine: State<'_, Engine>, work_id: String) -> Reply<WorkView> {
    blocking(&engine, move |engine| engine.open_work(&work_id)).await
}

#[tauri::command]
async fn serve_work(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.serve_work(&work_id);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn resume(engine: State<'_, Engine>, work_id: String) -> Reply<Resume> {
    blocking(&engine, move |engine| engine.resume(&work_id)).await
}

/// What moment it is for the app, in seconds since 1970: the system's, or the one the debug build
/// was told to read.
#[tauri::command]
fn clock_now() -> u32 {
    clock::now()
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
async fn branch_comments(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<Vec<CommentCard>> {
    blocking(&engine, move |engine| {
        engine.branch_comments(&work_id, &branch_id, &revision)
    })
    .await
}

#[tauri::command]
async fn save_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    blocks: Vec<BlockEdit>,
    base: String,
    keep_mine: bool,
    review: Option<CommentEditState>,
) -> Reply<SaveReceipt> {
    blocking(&engine, move |engine| {
        engine.save_branch(&work_id, &branch_id, blocks, &base, keep_mine, review)
    })
    .await
}

#[tauri::command]
async fn comment_action(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
    action: CommentAction,
) -> Reply<CommentReceipt> {
    blocking(&engine, move |engine| {
        let at = chrono::DateTime::from_timestamp(i64::from(clock::now()), 0)
            .map_or_else(String::new, |time| time.to_rfc3339());
        engine.comment_action(
            &work_id,
            &branch_id,
            &revision,
            action,
            &shell::decision_date(),
            &at,
        )
    })
    .await
}

#[tauri::command]
async fn copy_for_publishing(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<CopyReceipt> {
    blocking(&engine, move |engine| {
        engine.copy_for_publishing(
            &work_id,
            &branch_id,
            &revision,
            &shell::decision_date(),
            clipboard::write,
        )
    })
    .await
}

#[tauri::command]
async fn check_norm(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<NormReport> {
    blocking(&engine, move |engine| {
        engine.check_norm(&work_id, &branch_id, &shell::decision_date())
    })
    .await
}

#[tauri::command]
async fn fix_norm(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    base: String,
    placements: Option<Vec<CommentPlacement>>,
) -> Reply<SaveReceipt> {
    blocking(&engine, move |engine| {
        engine.fix_norm(&work_id, &branch_id, &base, placements)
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

#[tauri::command]
async fn move_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    action: BranchMove,
) -> Reply<MovedBranch> {
    blocking(&engine, move |engine| {
        engine.move_branch(&work_id, &branch_id, &action)
    })
    .await
}

#[tauri::command]
async fn branch_preparation(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Option<Preparation>> {
    blocking(&engine, move |engine| {
        engine.branch_preparation(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn publish_info(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<PublishInfo> {
    blocking(&engine, move |engine| {
        engine.publish_info(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn publish_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    blocks: Option<Vec<BlockEdit>>,
    base: String,
    review: Option<CommentEditState>,
) -> Reply<PublishReceipt> {
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.publish_branch(&work_id, &branch_id, blocks, &base, &date, review)
    })
    .await
}

/// The UI has saved what the author typed, or had nothing to save. What was saved and is in no
/// version yet goes into one, and then the app may close.
#[tauri::command]
async fn confirm_close(
    app: AppHandle,
    engine: State<'_, Engine>,
    closing: State<'_, Closing>,
) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.shutdown();
        Ok(())
    })
    .await?;
    closing.allow();
    app.exit(0);
    Ok(())
}

/// What the Versions tab lists for a branch: when its file last changed, and the versions that
/// changed it, newest first. Nothing is written.
#[tauri::command]
async fn branch_versions(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<VersionList> {
    blocking(&engine, move |engine| {
        engine.branch_versions(&work_id, &branch_id)
    })
    .await
}

/// What the root card's history lists for a root file. Nothing is written.
#[tauri::command]
async fn root_versions(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<VersionList> {
    blocking(&engine, move |engine| {
        engine.root_versions(&work_id, &root_id)
    })
    .await
}

/// A version of a branch as blocks, to be read without editing. Nothing is written.
#[tauri::command]
async fn version_text(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    version_id: String,
) -> Reply<VersionText> {
    blocking(&engine, move |engine| {
        engine.version_text(&work_id, &branch_id, &version_id)
    })
    .await
}

/// Puts a version's exact bytes back into the open branch's file and records the result as a new
/// version.
#[tauri::command]
async fn restore_version(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    version_id: String,
) -> Reply<BranchView> {
    blocking(&engine, move |engine| {
        engine.restore_version(&work_id, &branch_id, &version_id)
    })
    .await
}

#[tauri::command]
async fn spelling_settings(
    engine: State<'_, Engine>,
    edit: Option<SpellingEdit>,
) -> Reply<SpellingSettings> {
    blocking(&engine, move |engine| engine.spelling_settings(edit)).await
}

#[tauri::command]
async fn check_spelling(
    app: AppHandle,
    engine: State<'_, Engine>,
    work_id: String,
    paragraphs: Vec<SpellingParagraph>,
) -> Reply<SpellingCheck> {
    blocking(&engine, move |engine| {
        let context = engine.spelling_context(&work_id)?;
        let results = spelling::check(&app, &context, paragraphs)?;
        Ok(context.checked(results))
    })
    .await
}

#[tauri::command]
async fn claude_status(engine: State<'_, Engine>) -> Reply<ClaudeStatus> {
    Ok(engine.claude_status().await)
}

#[tauri::command]
async fn claude_auth(engine: State<'_, Engine>, sign_in: bool) -> Reply<ClaudeStatus> {
    Ok(engine.claude_auth(sign_in).await)
}

#[tauri::command]
fn cancel_claude_auth(engine: State<'_, Engine>) {
    engine.cancel_claude_auth();
}

#[tauri::command]
async fn claude_setup(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, |engine| engine.claude_setup()).await
}

#[tauri::command]
async fn codex_connection(engine: State<'_, Engine>, login: bool) -> Reply<CodexStatus> {
    Ok(engine.codex_connection(login).await)
}

#[tauri::command]
fn cancel_codex_login(engine: State<'_, Engine>) {
    engine.cancel_codex_login();
}

#[tauri::command]
async fn start_consistency(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.start_consistency(work_id, branch_id, revision)
    })
    .await
}

#[tauri::command]
async fn cycle_close(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<CycleClose> {
    blocking(&engine, move |engine| {
        engine.cycle_close(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn run_cycle_close(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.run_cycle_close(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn decide_cycle_close(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    id: String,
    choice: CloseDecision,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_cycle_close(&work_id, &branch_id, &id, choice)
    })
    .await
}

#[tauri::command]
async fn finish_cycle_close(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.finish_cycle_close(&work_id, &branch_id)
    })
    .await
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

#[tauri::command]
async fn start_review(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    lenses: Vec<String>,
    selection: Option<ReviewSelection>,
    model: Option<Model>,
) -> Reply<()> {
    if model == Some(Model::Codex) && !connections(&engine).await.1 {
        return Err(EngineError::Invalid("Codex is not connected".to_owned()).to_api());
    }
    blocking(&engine, move |engine| {
        engine.start_review(work_id, branch_id, lenses, selection, model)
    })
    .await
}

#[tauri::command]
async fn discuss_comment(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    request: DiscussionRequest,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.discuss_comment(work_id, branch_id, request)
    })
    .await
}

#[tauri::command]
async fn cancel_review(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.cancel_review();
        Ok(())
    })
    .await
}

#[tauri::command]
async fn conversations(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<Conversation>> {
    blocking(&engine, move |engine| engine.conversations(&work_id)).await
}

#[tauri::command]
async fn start_chat(
    engine: State<'_, Engine>,
    work_id: String,
    request: ChatRequest,
) -> Reply<String> {
    blocking(&engine, move |engine| engine.start_chat(work_id, request)).await
}

#[tauri::command]
async fn stop_chat(
    engine: State<'_, Engine>,
    work_id: String,
    conversation_id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.stop_chat(&work_id, &conversation_id);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn decide_chat(
    engine: State<'_, Engine>,
    work_id: String,
    conversation_id: String,
    proposal_id: String,
    action: ChatAction,
) -> Reply<Conversation> {
    blocking(&engine, move |engine| {
        engine.decide_chat(&work_id, &conversation_id, &proposal_id, action)
    })
    .await
}

#[tauri::command]
async fn listen_settings(
    engine: State<'_, Engine>,
    next: Option<ListenSettings>,
) -> Reply<ListenSettings> {
    blocking(&engine, move |engine| engine.listen_settings(next)).await
}

/// The appearance the space is shown in, or the one it is changed to.
#[tauri::command]
async fn appearance(engine: State<'_, Engine>, next: Option<Appearance>) -> Reply<Appearance> {
    blocking(&engine, move |engine| engine.appearance(next)).await
}

/// The model of each task and the models that are connected now.
#[tauri::command]
async fn models(engine: State<'_, Engine>) -> Reply<ModelSettings> {
    let (claude, codex) = connections(&engine).await;
    blocking(&engine, move |engine| engine.models(claude, codex)).await
}

/// Whether Claude and Codex are connected now.
async fn connections(engine: &Engine) -> (bool, bool) {
    let claude = engine.claude_status().await;
    let codex = engine.codex_connection(false).await;
    (
        matches!(claude, ClaudeStatus::Connected { .. }),
        codex == CodexStatus::Connected,
    )
}

/// Keeps the model the author chose for a task.
#[tauri::command]
async fn choose_model(engine: State<'_, Engine>, task: Task, model: Model) -> Reply<()> {
    let (_, codex) = connections(&engine).await;
    blocking(&engine, move |engine| {
        engine.choose_model(task, model, codex)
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

/// The folder of the author space.
#[tauri::command]
async fn space_folder(engine: State<'_, Engine>) -> Reply<String> {
    blocking(&engine, |engine| engine.space_folder()).await
}

/// Opens another folder, which the author picked, as the author space. Nothing is moved.
#[tauri::command]
async fn change_space(engine: State<'_, Engine>, folder: String) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.change_space(&folder)).await
}

/// The author's voice, shared across their works.
#[tauri::command]
async fn voice(engine: State<'_, Engine>) -> Reply<VoiceView> {
    blocking(&engine, |engine| engine.voice()).await
}

/// Turns "Polish my voice" on or off.
#[tauri::command]
async fn set_voice_polish(engine: State<'_, Engine>, polish: bool) -> Reply<bool> {
    blocking(&engine, move |engine| engine.set_voice_polish(polish)).await
}

/// Marks a passage of a branch as "this is it" for the ideal voice.
#[tauri::command]
async fn mark_voice(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    quote: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.mark_voice(&work_id, &branch_id, &quote)
    })
    .await
}

/// Edits the current voice's traits, or what the ideal voice declares, by hand.
#[tauri::command]
async fn edit_voice(engine: State<'_, Engine>, ideal: bool, text: String) -> Reply<()> {
    let part = if ideal {
        VoicePart::Ideal
    } else {
        VoicePart::Current
    };
    blocking(&engine, move |engine| engine.edit_voice(part, &text)).await
}

/// Sets the planned delivery date of the open branch, or clears it when no date is given.
#[tauri::command]
async fn set_branch_planned(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    planned: Option<String>,
    base: String,
) -> Reply<PlannedReceipt> {
    blocking(&engine, move |engine| {
        engine.set_branch_planned(&work_id, &branch_id, planned.as_deref(), &base)
    })
    .await
}

#[tauri::command]
fn set_focus_chrome<R: tauri::Runtime>(
    window: tauri::WebviewWindow<R>,
    focused: bool,
) -> Reply<()> {
    shell::set_focus_chrome(&window, focused).map_err(|detail| ApiError {
        code: ErrorCode::Io,
        detail: Some(detail.to_string()),
    })
}

/// Opens the Settings window beside the main one, or brings it to the front when it is open.
#[tauri::command]
fn open_settings(app: AppHandle) -> Reply<()> {
    crate::settings_window::open(&app).map_err(|detail| ApiError {
        code: ErrorCode::Io,
        detail: Some(detail),
    })
}

/// Debug builds only: switches every window of the app to the appearance named, as macOS does to
/// them when the system changes, so a check can watch the app follow the system. The installed app
/// has no such command: it takes the appearance from the system and from Settings.
#[cfg(debug_assertions)]
#[tauri::command]
fn debug_appearance(app: AppHandle, appearance: String) -> Reply<()> {
    use tauri::Manager;

    let Some(theme) = shell::debug_theme(&appearance) else {
        return Err(ApiError {
            code: ErrorCode::Invalid,
            detail: Some(format!("unknown appearance {appearance}")),
        });
    };
    for window in app.webview_windows().values() {
        window.set_theme(Some(theme)).map_err(|error| ApiError {
            code: ErrorCode::Io,
            detail: Some(error.to_string()),
        })?;
    }
    Ok(())
}

// Synchronous Tauri commands run on the main thread, which owns the system synthesizer.
#[tauri::command]
fn speech_voices() -> Reply<Vec<SpeechVoice>> {
    speech::voices().map_err(|error| error.to_api())
}

#[tauri::command]
fn speech_control(engine: State<'_, Engine>, control: SpeechControl) -> Reply<()> {
    speech::control(&engine, control).map_err(|error| error.to_api())
}

#[tauri::command]
fn dictation_model(dictation: State<'_, Dictation>) -> DictationModel {
    dictation.model()
}

#[tauri::command]
fn dictation_download(engine: State<'_, Engine>, dictation: State<'_, Dictation>) {
    dictation.download(&engine);
}

#[tauri::command]
fn dictation_pause(dictation: State<'_, Dictation>) {
    dictation.pause();
}

#[tauri::command]
async fn dictation_remove(engine: State<'_, Engine>, dictation: State<'_, Dictation>) -> Reply<()> {
    let (engine, dictation) = (engine.inner().clone(), dictation.inner().clone());
    tauri::async_runtime::spawn_blocking(move || dictation.remove(&engine))
        .await
        .map_err(|error| EngineError::Io(error.to_string()).to_api())?
        .map_err(|error| error.to_api())
}

#[tauri::command]
fn dictation_start(engine: State<'_, Engine>, dictation: State<'_, Dictation>) {
    dictation.start(&engine);
}

#[tauri::command]
fn dictation_stop(dictation: State<'_, Dictation>) {
    dictation.stop();
}

#[tauri::command]
async fn list_roots(engine: State<'_, Engine>, work_id: String) -> Reply<RootCatalogue> {
    blocking(&engine, move |engine| engine.list_roots(&work_id)).await
}

#[tauri::command]
async fn open_root(engine: State<'_, Engine>, work_id: String, root_id: String) -> Reply<RootView> {
    blocking(&engine, move |engine| engine.open_root(&work_id, &root_id)).await
}

#[tauri::command]
async fn preview_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
    group_id: Option<String>,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.preview_root(&work_id, &type_id, &name, group_id.as_deref())
    })
    .await
}

#[tauri::command]
async fn create_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
    group_id: Option<String>,
) -> Reply<RootView> {
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.create_root(&work_id, &type_id, &name, &date, group_id.as_deref())
    })
    .await
}

#[tauri::command]
async fn rename_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    name: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.rename_root(&work_id, &root_id, &base, &name)
    })
    .await
}

#[tauri::command]
async fn create_root_group(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.create_root_group(&work_id, &type_id, &name)
    })
    .await
}

#[tauri::command]
async fn reorder_roots(
    engine: State<'_, Engine>,
    work_id: String,
    order: Vec<(String, String)>,
) -> Reply<Vec<vivarium_engine::RootSummary>> {
    blocking(&engine, move |engine| {
        engine.reorder_roots(&work_id, &order)
    })
    .await
}

#[tauri::command]
async fn move_root_to_group(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    root_id: String,
    group_id: String,
    base: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.move_root_to_group(&work_id, &type_id, &root_id, &group_id, &base)
    })
    .await
}

#[tauri::command]
async fn save_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    changes: RootEdits,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.save_root(&work_id, &root_id, &base, changes)
    })
    .await
}

const ROOT_COMMANDS: &[&str] = &[
    "list_roots",
    "open_root",
    "preview_root",
    "create_root",
    "save_root",
    "rename_root",
    "create_root_group",
    "reorder_roots",
    "move_root_to_group",
    "work_map",
    "work_metrics",
    "project_health",
    "branch_mentions",
    "mention_preview",
    "root_mentions",
    "dismiss_mention",
];

const SPACE_COMMANDS: &[&str] = &[
    "space_status",
    "voice",
    "set_voice_polish",
    "mark_voice",
    "edit_voice",
    "dictation_model",
    "dictation_download",
    "dictation_pause",
    "dictation_remove",
    "dictation_start",
    "dictation_stop",
    "default_author_folder",
    "pick_author_folder",
    "preview_space",
    "choose_space",
    "forget_missing_work",
    "locate_missing_work",
    "new_tree_options",
    "save_tree_draft",
    "discard_tree_draft",
    "discuss_tree",
    "create_tree",
];

/// Every command the UI may call.
pub(crate) fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    let agents = agent_handler();
    let workspace = workspace_handler();
    let roots = roots_handler();
    let space = space_handler();
    move |invoke| match invoke.message.command() {
        "cycle_close"
        | "run_cycle_close"
        | "decide_cycle_close"
        | "finish_cycle_close"
        | "start_review"
        | "cancel_review"
        | "start_consistency"
        | "cancel_claude_auth"
        | "cancel_codex_login"
        | "discuss_comment"
        | "conversations"
        | "start_chat"
        | "stop_chat"
        | "decide_chat"
        | "draft_state"
        | "draft_direction"
        | "draft_action"
        | "migration_offers"
        | "migration"
        | "run_migration_proposal"
        | "decide_migration_group"
        | "correct_migration_item"
        | "apply_migration"
        | "undo_migration" => agents(invoke),
        name if name.starts_with("claude_") || name.starts_with("codex_") => agents(invoke),
        name if ROOT_COMMANDS.contains(&name) => roots(invoke),
        name if SPACE_COMMANDS.contains(&name) => space(invoke),
        _ => workspace(invoke),
    }
}

fn agent_handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        claude_status,
        claude_auth,
        cancel_claude_auth,
        claude_setup,
        codex_connection,
        cancel_codex_login,
        start_consistency,
        cycle_close,
        run_cycle_close,
        decide_cycle_close,
        finish_cycle_close,
        start_review,
        cancel_review,
        discuss_comment,
        conversations,
        start_chat,
        stop_chat,
        decide_chat,
        draft_state,
        draft_direction,
        draft_action,
        migration_offers,
        migration,
        run_migration_proposal,
        decide_migration_group,
        correct_migration_item,
        apply_migration,
        undo_migration,
    ]
}

fn workspace_handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        move_branch,
        branch_preparation,
        set_focus_chrome,
        confirm_close,
        open_work,
        serve_work,
        resume,
        clock_now,
        close_work,
        open_branch,
        peek_branch,
        branch_comments,
        save_branch,
        comment_action,
        copy_for_publishing,
        check_norm,
        fix_norm,
        publish_info,
        publish_branch,
        add_options,
        add_branch,
        branch_versions,
        root_versions,
        version_text,
        restore_version,
        check_spelling,
        spelling_settings,
        listen_settings,
        speech_voices,
        speech_control,
        appearance,
        models,
        choose_model,
        text_settings,
        space_folder,
        change_space,
        set_branch_planned,
        open_settings,
        #[cfg(debug_assertions)]
        debug_appearance
    ]
}

fn roots_handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        list_roots,
        open_root,
        preview_root,
        create_root,
        save_root,
        rename_root,
        create_root_group,
        reorder_roots,
        move_root_to_group,
        work_map,
        work_metrics,
        project_health,
        branch_mentions,
        mention_preview,
        root_mentions,
        dismiss_mention,
    ]
}

fn space_handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        space_status,
        voice,
        set_voice_polish,
        mark_voice,
        edit_voice,
        dictation_model,
        dictation_download,
        dictation_pause,
        dictation_remove,
        dictation_start,
        dictation_stop,
        default_author_folder,
        pick_author_folder,
        preview_space,
        choose_space,
        forget_missing_work,
        locate_missing_work,
        new_tree_options,
        save_tree_draft,
        discard_tree_draft,
        discuss_tree,
        create_tree,
    ]
}

#[tauri::command]
async fn draft_state(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<DraftState> {
    blocking(&engine, move |engine| {
        engine.draft_state(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn draft_direction(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.draft_direction(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn draft_action(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    action: DraftAction,
) -> Reply<DraftState> {
    blocking(&engine, move |engine| {
        engine.draft_action(&work_id, &branch_id, action)
    })
    .await
}

#[tauri::command]
async fn work_metrics(
    engine: State<'_, Engine>,
    work_id: String,
    draft: Option<vivarium_engine::MetricsDraft>,
) -> Reply<vivarium_engine::WorkMetrics> {
    blocking(&engine, move |engine| engine.work_metrics(&work_id, draft)).await
}

#[tauri::command]
async fn project_health(
    engine: State<'_, Engine>,
    work_id: String,
) -> Reply<Vec<vivarium_engine::HealthFinding>> {
    blocking(&engine, move |engine| engine.project_health(&work_id)).await
}

#[tauri::command]
pub(crate) async fn branch_mentions(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    paragraphs: Vec<vivarium_engine::MentionParagraph>,
) -> Reply<Vec<vivarium_engine::MentionMark>> {
    blocking(&engine, move |engine| {
        engine.branch_mentions(&work_id, &branch_id, paragraphs)
    })
    .await
}

#[tauri::command]
pub(crate) async fn mention_preview(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<vivarium_engine::PreviewRoot> {
    blocking(&engine, move |engine| {
        engine.mention_preview(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn root_mentions(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    draft: Option<vivarium_engine::MentionDraft>,
) -> Reply<vivarium_engine::RootMentions> {
    blocking(&engine, move |engine| {
        engine.root_mentions(&work_id, &root_id, draft)
    })
    .await
}

#[tauri::command]
pub(crate) async fn dismiss_mention(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
    mark: vivarium_engine::MentionMark,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_mention(&work_id, &branch_id, &revision, mark)
    })
    .await
}

#[tauri::command]
async fn work_map(
    engine: State<'_, Engine>,
    work_id: String,
    group: Option<String>,
    current: Option<String>,
) -> Reply<MapView> {
    blocking(&engine, move |engine| {
        engine.work_map(&work_id, group.as_deref(), current.as_deref())
    })
    .await
}
