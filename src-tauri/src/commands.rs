//! The commands the UI calls. Each one validates nothing the engine does not, calls one engine
//! function off the async threads, and maps its error to the one shape the UI switches on.

use tauri::{AppHandle, State};
use vivarium_engine::{
    AddOption, AddedBranch, ApiError, Appearance, BlockEdit, BranchView, ChatAction, ChatRequest,
    ClaudeStatus, CloseDecision, CommentAction, CommentCard, CommentEditState, CommentPlacement,
    CommentReceipt, Conversation, CopyReceipt, CycleClose, DiscussionRequest, Engine, EngineError,
    ErrorCode, ListenSettings, MapView, NormReport, PlannedReceipt, PublishInfo, PublishReceipt,
    Resume, ReviewSelection, ReviewStage, RootCatalogue, RootEdits, RootView, SaveReceipt,
    SpaceStatus, SpeechControl, SpeechVoice, SpellingCheck, SpellingEdit, SpellingParagraph,
    SpellingSettings, VersionList, VersionText, WorkView,
};

use crate::{
    clipboard, clock,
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
async fn start_review(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    lenses: Vec<String>,
    selection: Option<ReviewSelection>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.start_review(work_id, branch_id, lenses, selection)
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

/// Every command the UI may call.
pub(crate) const HANDLER: fn(tauri::ipc::Invoke) -> bool = tauri::generate_handler![
    space_status,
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
    version_text,
    restore_version,
    check_spelling,
    spelling_settings,
    claude_status,
    claude_auth,
    cancel_claude_auth,
    claude_setup,
    start_review,
    discuss_comment,
    conversations,
    start_chat,
    stop_chat,
    decide_chat,
    cycle_close,
    run_cycle_close,
    decide_cycle_close,
    finish_cycle_close,
    cancel_review,
    listen_settings,
    speech_voices,
    speech_control,
    list_roots,
    open_root,
    branch_mentions,
    mention_preview,
    root_mentions,
    work_map,
    work_metrics,
    project_health,
    dismiss_mention,
    preview_root,
    create_root,
    save_root,
    rename_root,
    create_root_group,
    reorder_roots,
    move_root_to_group,
    appearance,
    set_branch_planned,
    open_settings,
    #[cfg(debug_assertions)]
    debug_appearance
];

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
