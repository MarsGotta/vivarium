//! The assistants: their runs, the chat, the reviews, their memory and what they propose.

use super::{Reply, blocking, off_thread};
use tauri::State;
use vivarium_engine::{
    AgentContext, AgentDocument, AgentDocumentView, AgentLayer, ChatAction, ChatRequest,
    ClaudeStatus, CloseDecision, CloseProposal, CodexStatus, Conversation, ConversationChange,
    CycleClose, DictationModel, DiscussionRequest, DraftAction, DraftState, Effort, Engine,
    LastReading, MarkedEntry, MemoryView, Model, ModelCatalogue, ParagraphProposal, ReadingRequest,
    ReviewStage, SecondReadingRequest, SecondReadingRun, SecondReadingSkip, SecondReadingState,
    SecondReadingTrigger, SkillInfo, SkillMode, Task, TaskRoute, TrayDecision, TrayItem, UndoScope,
    ViewDocument, ViewMarksOutcome, ViewMarksReading,
};

area! {
    claude_status,
    claude_auth,
    cancel_claude_auth,
    claude_setup,
    codex_connection,
    cancel_codex_login,
    start_readings,
    reading_choice,
    last_reading,
    cycle_close,
    run_cycle_close,
    decide_cycle_close,
    finish_cycle_close,
    discuss_comment,
    cancel_review,
    stop_close,
    conversations,
    start_chat,
    stop_chat,
    change_conversation,
    save_conversation_as_note,
    delete_conversation,
    restore_conversation,
    close_chat,
    undo_proposal,
    decide_chat,
    draft_state,
    draft_direction,
    draft_action,
    second_reading_setting,
    second_reading_state,
    start_second_reading,
    second_reading_run,
    skip_second_reading,
    agent_context,
    agent_document,
    save_agent_document,
    agent_memory,
    delete_agent_memory,
    agent_models,
    choose_agent_model,
    model_catalogue,
    tray,
    decide_tray,
    propagation,
    run_propagation,
    decide_propagation,
    skills,
    set_skill_mode,
    set_skill_hidden,
    live_health,
    codex_setup,
    view_marks_reading,
    run_view_marks,
    run_head_example,
    stop_view_marks,
    paragraph_proposals,
    accept_paragraph_proposal,
    dismiss_paragraph_proposal,
    serve_work,
}

#[tauri::command]
async fn claude_status(engine: State<'_, Engine>) -> Reply<ClaudeStatus> {
    engine.forget_model_list(Model::Claude);
    Ok(engine.claude_status().await)
}

#[tauri::command]
async fn claude_auth(engine: State<'_, Engine>, sign_in: bool) -> Reply<ClaudeStatus> {
    engine.forget_model_list(Model::Claude);
    Ok(engine.claude_auth(sign_in).await)
}

#[tauri::command]
fn cancel_claude_auth(engine: State<'_, Engine>) {
    engine.cancel_claude_auth();
}

/// Opens Anthropic's instructions to install Claude Code, in the default browser.
#[tauri::command]
async fn claude_setup() -> Reply<()> {
    off_thread(|| crate::mac::finder::url("https://code.claude.com/docs/en/setup")).await
}

#[tauri::command]
async fn codex_connection(engine: State<'_, Engine>, login: bool) -> Reply<CodexStatus> {
    engine.forget_model_list(Model::Codex);
    Ok(engine.codex_connection(login).await)
}

#[tauri::command]
fn cancel_codex_login(engine: State<'_, Engine>) {
    engine.cancel_codex_login();
}

#[tauri::command]
async fn start_readings(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    request: ReadingRequest,
) -> Reply<()> {
    let can_answer = engine.named_can_answer(request.model).await;
    blocking(&engine, move |engine| {
        engine.start_readings(work_id, branch_id, request, can_answer)
    })
    .await
}

#[tauri::command]
async fn reading_choice(
    engine: State<'_, Engine>,
    next: Option<Vec<String>>,
) -> Reply<Option<Vec<String>>> {
    blocking(&engine, move |engine| engine.reading_choice(next)).await
}

#[tauri::command]
async fn last_reading(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Option<LastReading>> {
    blocking(&engine, move |engine| {
        engine.last_reading(&work_id, &branch_id)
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
async fn stop_close(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.stop_close();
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

/// Changes the name of a conversation, or keeps it on top of the list.
#[tauri::command]
async fn change_conversation(
    engine: State<'_, Engine>,
    work_id: String,
    conversation_id: String,
    change: ConversationChange,
) -> Reply<Conversation> {
    blocking(&engine, move |engine| {
        engine.change_conversation(&work_id, &conversation_id, change)
    })
    .await
}

/// Keeps a conversation as a new note of the notebook, which can be taken back.
#[tauri::command]
async fn save_conversation_as_note(
    engine: State<'_, Engine>,
    work_id: String,
    conversation_id: String,
) -> Reply<MarkedEntry> {
    blocking(&engine, move |engine| {
        engine.save_conversation_as_note(&work_id, &conversation_id)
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
    let connected = engine.connected_assistants().await;
    blocking(&engine, move |engine| {
        engine.second_reading_setting(enabled, connected)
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
    let connected = engine.connected_assistants().await;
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
    request: SecondReadingRequest,
) -> Reply<SecondReadingState> {
    let connected = engine.connected_assistants().await;
    blocking(&engine, move |engine| {
        engine.start_second_reading(&work_id, &branch_id, request, connected)
    })
    .await
}

/// The second reading of a part under way, or the last one since the app opened.
#[tauri::command]
async fn second_reading_run(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Option<SecondReadingRun>> {
    blocking(&engine, move |engine| {
        engine.second_reading_run(&work_id, &branch_id)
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
async fn agent_models(engine: State<'_, Engine>) -> Reply<Vec<TaskRoute>> {
    let codex = engine.codex_connected().await;
    blocking(&engine, move |engine| engine.agent_models(codex)).await
}

/// Keeps the model and the effort the author chose for a kind of task; none of them takes it back to the default.
#[tauri::command]
async fn choose_agent_model(
    engine: State<'_, Engine>,
    task: Task,
    model: Option<String>,
    effort: Option<Effort>,
) -> Reply<Vec<TaskRoute>> {
    let codex = engine.codex_connected().await;
    blocking(&engine, move |engine| {
        engine.choose_agent_model(task, model, effort, codex)
    })
    .await
}

/// The models each tool offers on this Mac, to choose among.
#[tauri::command]
async fn model_catalogue(engine: State<'_, Engine>) -> Reply<ModelCatalogue> {
    Ok(engine.model_catalogue().await)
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

#[tauri::command]
async fn propagation(
    engine: State<'_, Engine>,
    work_id: String,
    decision_id: String,
) -> Reply<Vec<CloseProposal>> {
    blocking(&engine, move |engine| {
        engine.propagation(&work_id, &decision_id)
    })
    .await
}

#[tauri::command]
async fn run_propagation(
    engine: State<'_, Engine>,
    work_id: String,
    decision_id: String,
) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.run_propagation(&work_id, &decision_id)
    })
    .await
}

#[tauri::command]
async fn decide_propagation(
    engine: State<'_, Engine>,
    work_id: String,
    decision_id: String,
    id: String,
    choice: CloseDecision,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_propagation(&work_id, &decision_id, &id, choice)
    })
    .await
}

/// The skills in the author space, each with the mode the author gave it.
#[tauri::command]
async fn skills(engine: State<'_, Engine>) -> Reply<Vec<SkillInfo>> {
    blocking(&engine, |engine| engine.skills()).await
}

/// Keeps the mode the author chose for one skill.
#[tauri::command]
async fn set_skill_mode(engine: State<'_, Engine>, name: String, mode: SkillMode) -> Reply<()> {
    blocking(&engine, move |engine| engine.set_skill_mode(&name, mode)).await
}

/// Keeps whether the author hides one skill.
#[tauri::command]
async fn set_skill_hidden(engine: State<'_, Engine>, name: String, hidden: bool) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_skill_hidden(&name, hidden)
    })
    .await
}

/// What is wrong with the connections and the dictation model now, from what the app saw of them.
#[tauri::command]
fn live_health(
    claude: ClaudeStatus,
    codex: CodexStatus,
    model: DictationModel,
) -> Vec<vivarium_engine::HealthFinding> {
    vivarium_engine::live_findings(&claude, codex, &model)
}

/// Opens OpenAI's instructions to install the Codex command, in the default browser.
#[tauri::command]
async fn codex_setup() -> Reply<()> {
    off_thread(|| crate::mac::finder::url("https://developers.openai.com/codex/cli")).await
}

/// How many paragraphs of a document carry no mark its view recognises. Nothing is asked of the AI.
#[tauri::command]
async fn view_marks_reading(
    engine: State<'_, Engine>,
    document: ViewDocument,
) -> Reply<ViewMarksReading> {
    blocking(&engine, move |engine| engine.view_marks_reading(&document)).await
}

/// Asks the AI for the marks a document's paragraphs lack, and waits for it.
#[tauri::command]
async fn run_view_marks(
    engine: State<'_, Engine>,
    document: ViewDocument,
) -> Reply<ViewMarksOutcome> {
    blocking(&engine, move |engine| engine.run_view_marks(&document)).await
}

/// Asks the AI for one example paragraph of the head of the Tono at `block`, and waits for it.
#[tauri::command]
async fn run_head_example(
    engine: State<'_, Engine>,
    document: ViewDocument,
    block: u32,
) -> Reply<ViewMarksOutcome> {
    blocking(&engine, move |engine| {
        engine.run_head_example(&document, block)
    })
    .await
}

/// Stops the run that is proposing marks.
#[tauri::command]
async fn stop_view_marks(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.stop_view_marks();
        Ok(())
    })
    .await
}

/// The paragraphs the AI proposed for a document and the author has not decided.
#[tauri::command]
async fn paragraph_proposals(
    engine: State<'_, Engine>,
    document: ViewDocument,
) -> Reply<Vec<ParagraphProposal>> {
    blocking(&engine, move |engine| engine.paragraph_proposals(&document)).await
}

/// Writes a proposed paragraph in its document, over the revision it was read at.
#[tauri::command]
async fn accept_paragraph_proposal(
    engine: State<'_, Engine>,
    document: ViewDocument,
    id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.accept_paragraph_proposal(&document, &id)
    })
    .await
}

/// Sets a proposed paragraph aside: nothing of the document changes.
#[tauri::command]
async fn dismiss_paragraph_proposal(
    engine: State<'_, Engine>,
    document: ViewDocument,
    id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_paragraph_proposal(&document, &id)
    })
    .await
}

#[tauri::command]
async fn serve_work(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.serve_work(&work_id);
        Ok(())
    })
    .await
}
