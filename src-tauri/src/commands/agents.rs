//! The AI flows the author starts: connections to Claude and Codex, review, chat, drafts, the close of a cycle and consistency.

use super::{Reply, blocking, connections};
use tauri::State;
use vivarium_engine::{
    AgentContext, AgentDocument, AgentDocumentView, AgentLayer, ChatAction, ChatRequest,
    ClaudeStatus, CloseDecision, CodexStatus, Conversation, CycleClose, DiscussionRequest,
    DraftAction, DraftState, Duty, DutyRoute, Effort, Engine, EngineError, MemoryView, Model,
    ReviewSelection, ReviewStage, SecondReadingSkip, SecondReadingState, SecondReadingTrigger,
    TrayDecision, TrayItem, UndoScope,
};

area! {
    claude_status,
    claude_auth,
    cancel_claude_auth,
    claude_setup,
    codex_connection,
    cancel_codex_login,
    start_consistency,
    start_copyedit,
    cycle_close,
    run_cycle_close,
    decide_cycle_close,
    finish_cycle_close,
    start_review,
    discuss_comment,
    cancel_review,
    conversations,
    start_chat,
    stop_chat,
    close_chat,
    delete_conversation,
    restore_conversation,
    decide_chat,
    undo_proposal,
    draft_state,
    draft_direction,
    draft_action,
    second_reading_setting,
    second_reading_state,
    start_second_reading,
    skip_second_reading,
    agent_context,
    agent_document,
    save_agent_document,
    agent_memory,
    delete_agent_memory,
    agent_models,
    choose_agent_model,
    tray,
    decide_tray,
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
async fn start_copyedit(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.start_copyedit(work_id, branch_id, revision)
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

/// Deletes a conversation of the work: it stays in the versions, and can be taken back for a while.
#[tauri::command]
async fn delete_conversation(
    engine: State<'_, Engine>,
    work_id: String,
    conversation_id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.delete_conversation(&work_id, &conversation_id)
    })
    .await
}

/// Takes back the deletion of the conversation deleted last.
#[tauri::command]
async fn restore_conversation(
    engine: State<'_, Engine>,
    work_id: String,
    conversation_id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.restore_conversation(&work_id, &conversation_id)
    })
    .await
}

#[tauri::command]
async fn close_chat(
    engine: State<'_, Engine>,
    work_id: String,
    conversation_id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.close_chat(&work_id, &conversation_id);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn undo_proposal(
    engine: State<'_, Engine>,
    work_id: String,
    scope: UndoScope,
    proposal_id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.undo_proposal(&work_id, scope, &proposal_id)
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

/// Whether the app runs the second reading by itself before a part is approved, or changes it.
#[tauri::command]
async fn second_reading_setting(engine: State<'_, Engine>, enabled: Option<bool>) -> Reply<bool> {
    blocking(&engine, move |engine| {
        engine.second_reading_setting(enabled)
    })
    .await
}

/// What the open part offers before it is approved: the model that would read, and what its history says.
#[tauri::command]
async fn second_reading_state(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<SecondReadingState> {
    let connected = connections(&engine).await;
    blocking(&engine, move |engine| {
        engine.second_reading_state(&work_id, &branch_id, connected)
    })
    .await
}

/// Starts the independent second reading of the open part.
#[tauri::command]
async fn start_second_reading(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    trigger: SecondReadingTrigger,
) -> Reply<SecondReadingState> {
    let connected = connections(&engine).await;
    blocking(&engine, move |engine| {
        engine.start_second_reading(&work_id, &branch_id, trigger, connected)
    })
    .await
}

/// Writes to the part's history that the author went on without the second reading, and why.
#[tauri::command]
async fn skip_second_reading(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    reason: SecondReadingSkip,
    trigger: SecondReadingTrigger,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.skip_second_reading(&work_id, &branch_id, reason, trigger)
    })
    .await
}

/// The pieces the next chat turn would send, the author's memories and what the last turn sent.
#[tauri::command]
async fn agent_context(engine: State<'_, Engine>, work_id: Option<String>) -> Reply<AgentContext> {
    blocking(&engine, move |engine| {
        engine.agent_context(work_id.as_deref())
    })
    .await
}

/// One of the documents the author edits as plain text for the team.
#[tauri::command]
async fn agent_document(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    document: AgentDocument,
) -> Reply<AgentDocumentView> {
    blocking(&engine, move |engine| {
        engine.agent_document(work_id.as_deref(), document)
    })
    .await
}

/// Keeps the author's text of one of those documents, if her file is as she opened it.
#[tauri::command]
async fn save_agent_document(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    document: AgentDocument,
    text: String,
    base: Option<String>,
) -> Reply<AgentDocumentView> {
    blocking(&engine, move |engine| {
        engine.save_agent_document(work_id.as_deref(), document, &text, base.as_deref())
    })
    .await
}

/// One memory the author keeps, in full.
#[tauri::command]
async fn agent_memory(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    layer: AgentLayer,
    slug: String,
) -> Reply<MemoryView> {
    blocking(&engine, move |engine| {
        engine.agent_memory(work_id.as_deref(), layer, &slug)
    })
    .await
}

/// Deletes one memory: only the author does.
#[tauri::command]
async fn delete_agent_memory(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    layer: AgentLayer,
    slug: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.delete_agent_memory(work_id.as_deref(), layer, &slug)
    })
    .await
}

/// The model and the effort of each kind of task in the author space, with the defaults.
#[tauri::command]
async fn agent_models(engine: State<'_, Engine>) -> Reply<Vec<DutyRoute>> {
    let (_, codex) = connections(&engine).await;
    blocking(&engine, move |engine| engine.agent_models(codex)).await
}

/// Keeps the model and the effort the author chose for a kind of task; none of them takes it back to the default.
#[tauri::command]
async fn choose_agent_model(
    engine: State<'_, Engine>,
    duty: Duty,
    model: Option<String>,
    effort: Option<Effort>,
) -> Reply<Vec<DutyRoute>> {
    let (_, codex) = connections(&engine).await;
    blocking(&engine, move |engine| {
        engine.choose_agent_model(duty, model, effort, codex)
    })
    .await
}

/// What waits in the review tray «Por revisar».
#[tauri::command]
async fn tray(engine: State<'_, Engine>, work_id: Option<String>) -> Reply<Vec<TrayItem>> {
    blocking(&engine, move |engine| engine.tray(work_id.as_deref())).await
}

/// Accepts, edits and accepts, or rejects a proposal of the tray.
#[tauri::command]
async fn decide_tray(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    id: String,
    decision: TrayDecision,
) -> Reply<Vec<TrayItem>> {
    blocking(&engine, move |engine| {
        engine.decide_tray(work_id.as_deref(), &id, decision)
    })
    .await
}
