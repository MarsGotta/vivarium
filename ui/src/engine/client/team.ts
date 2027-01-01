// The assistants: their runs, the chat, the reviews, their memory and what they propose.
import { call, emit, listen } from '../call';
import type {
  AgentContext,
  AgentDocument,
  AgentDocumentView,
  AgentLayer,
  ChatAction,
  ChatRequest,
  ChatUpdate,
  ChatWriting,
  ClaudeStatus,
  CloseDecision,
  CloseProposal,
  CodexStatus,
  CommentCreated,
  Conversation,
  ConversationChange,
  CycleClose,
  DictationModel,
  DiscussionRequest,
  DraftAction,
  DraftState,
  DraftUpdate,
  Effort,
  HealthFinding,
  LastReading,
  MarkedEntry,
  MemoryView,
  ModelCatalogue,
  ParagraphProposal,
  ReadingRequest,
  ReviewProgress,
  ReviewStage,
  SecondReadingRequest,
  SecondReadingRun,
  SecondReadingSkip,
  SecondReadingState,
  SecondReadingTrigger,
  SkillInfo,
  SkillMode,
  Task,
  TaskRoute,
  TrayDecision,
  TrayItem,
  TrayOffer,
  UndoScope,
  ViewDocument,
  ViewMarksOutcome,
  ViewMarksReading,
} from '../bindings';

/** What the main window says to Settings when it is asked to prepare the team. */
export type PrepareTeamAnswer = 'started' | 'noWork' | 'blocked';

export const team = {
  draftState: (workId: string, branchId: string) => call<DraftState>('draft_state', { workId, branchId }),
  draftDirection: (workId: string, branchId: string) => call<string>('draft_direction', { workId, branchId }),
  draftAction: (workId: string, branchId: string, action: DraftAction) =>
    call<DraftState>('draft_action', { workId, branchId, action }),
  onDraftUpdated: (handler: (update: DraftUpdate) => void) =>
    listen<DraftUpdate>('draft-updated', ({ payload }) => handler(payload)),
  /** An agent at work, whichever it is, has given a sign of life. */
  onAgentHeard: (handler: () => void): Promise<() => void> => listen('agent-heard', () => handler()),
  onClaudeStandsIn: (handler: () => void): Promise<() => void> => listen('claude-stands-in', () => handler()),
  propagation: (workId: string, decisionId: string) => call<CloseProposal[]>('propagation', { workId, decisionId }),
  runPropagation: (workId: string, decisionId: string) => call<ReviewStage>('run_propagation', { workId, decisionId }),
  decidePropagation: (workId: string, decisionId: string, id: string, choice: CloseDecision) =>
    call<void>('decide_propagation', { workId, decisionId, id, choice }),
  claudeStatus: () => call<ClaudeStatus>('claude_status'),
  claudeAuth: (signIn: boolean) => call<ClaudeStatus>('claude_auth', { signIn }),
  cancelClaudeAuth: () => call<void>('cancel_claude_auth'),
  claudeSetup: () => call<void>('claude_setup'),
  codexConnection: (login: boolean) => call<CodexStatus>('codex_connection', { login }),
  cancelCodexLogin: () => call<void>('cancel_codex_login'),
  startReadings: (workId: string, branchId: string, request: ReadingRequest) =>
    call<void>('start_readings', { workId, branchId, request }),
  // Which readings the author last chose; with `next`, the choice from now on.
  readingChoice: (next: string[] | null = null) => call<string[] | null>('reading_choice', { next }),
  lastReading: (workId: string, branchId: string) => call<LastReading | null>('last_reading', { workId, branchId }),
  discussComment: (workId: string, branchId: string, request: DiscussionRequest) =>
    call<void>('discuss_comment', { workId, branchId, request }),
  cancelReview: () => call<void>('cancel_review'),
  stopClose: () => call<void>('stop_close'),
  secondReadingSetting: (enabled: boolean | null = null) => call<boolean>('second_reading_setting', { enabled }),
  secondReadingState: (workId: string, branchId: string) => call<SecondReadingState>('second_reading_state', { workId, branchId }),
  // The reading of a part under way, or its last one since the app opened: it asks no program and can be read at every save.
  secondReadingRun: (workId: string, branchId: string) => call<SecondReadingRun | null>('second_reading_run', { workId, branchId }),
  startSecondReading: (workId: string, branchId: string, request: SecondReadingRequest) =>
    call<SecondReadingState>('start_second_reading', { workId, branchId, request }),
  skipSecondReading: (workId: string, branchId: string, reason: SecondReadingSkip, trigger: SecondReadingTrigger) =>
    call<void>('skip_second_reading', { workId, branchId, reason, trigger }),
  onReviewProgress: (handler: (progress: ReviewProgress) => void): Promise<() => void> =>
    listen<ReviewProgress>('review-progress', (event) => handler(event.payload)),
  /** The pieces the next chat turn would send, the author's memories and what the last turn sent. */
  agentContext: (workId: string | null) => call<AgentContext>('agent_context', { workId }),
  agentDocument: (workId: string | null, document: AgentDocument) => call<AgentDocumentView>('agent_document', { workId, document }),
  saveAgentDocument: (workId: string | null, document: AgentDocument, text: string, base: string | null) =>
    call<AgentDocumentView>('save_agent_document', { workId, document, text, base }),
  agentMemory: (workId: string | null, layer: AgentLayer, slug: string) => call<MemoryView>('agent_memory', { workId, layer, slug }),
  deleteAgentMemory: (workId: string | null, layer: AgentLayer, slug: string) => call<void>('delete_agent_memory', { workId, layer, slug }),
  /** The model and the effort of each kind of task in the author space, with the defaults. */
  agentModels: () => call<TaskRoute[]>('agent_models'),
  modelCatalogue: () => call<ModelCatalogue>('model_catalogue'),
  chooseAgentModel: (task: Task, model: string | null, effort: Effort | null) =>
    call<TaskRoute[]>('choose_agent_model', { task, model, effort }),
  /** What waits in the review tray «Por revisar». */
  tray: (workId: string | null) => call<TrayItem[]>('tray', { workId }),
  decideTray: (workId: string | null, id: string, decision: TrayDecision) => call<TrayItem[]>('decide_tray', { workId, id, decision }),
  onTrayChanged: (handler: (workId: string) => void): Promise<() => void> => listen<string>('tray-changed', (event) => handler(event.payload)),
  onTrayOffered: (handler: (offer: TrayOffer) => void): Promise<() => void> => listen<TrayOffer>('tray-offered', (event) => handler(event.payload)),
  conversations: (workId: string) => call<Conversation[]>('conversations', { workId }),
  startChat: (workId: string, request: ChatRequest) => call<string>('start_chat', { workId, request }),
  stopChat: (workId: string, conversationId: string) => call<void>('stop_chat', { workId, conversationId }),
  closeChat: (workId: string, conversationId: string) => call<void>('close_chat', { workId, conversationId }),
  changeConversation: (workId: string, conversationId: string, change: ConversationChange) =>
    call<Conversation>('change_conversation', { workId, conversationId, change }),
  saveConversationAsNote: (workId: string, conversationId: string) =>
    call<MarkedEntry>('save_conversation_as_note', { workId, conversationId }),
  deleteConversation: (workId: string, conversationId: string) =>
    call<void>('delete_conversation', { workId, conversationId }),
  restoreConversation: (workId: string, conversationId: string) =>
    call<void>('restore_conversation', { workId, conversationId }),
  undoProposal: (workId: string, scope: UndoScope, proposalId: string) =>
    call<void>('undo_proposal', { workId, scope, proposalId }),
  decideChat: (workId: string, conversationId: string, proposalId: string, action: ChatAction) =>
    call<Conversation>('decide_chat', { workId, conversationId, proposalId, action }),
  onChatUpdated: (handler: (update: ChatUpdate) => void): Promise<() => void> =>
    listen<ChatUpdate>('chat-updated', (event) => handler(event.payload)),
  onChatWriting: (handler: (reply: ChatWriting) => void): Promise<() => void> =>
    listen<ChatWriting>('chat-writing', (event) => handler(event.payload)),
  serveWork: (workId: string) => call<void>('serve_work', { workId }),
  liveHealth: (claude: ClaudeStatus, codex: CodexStatus, model: DictationModel): Promise<HealthFinding[]> =>
    call<HealthFinding[]>('live_health', { claude, codex, model }),
  codexSetup: () => call<void>('codex_setup'),
  cycleClose: (workId: string, branchId: string) => call<CycleClose>('cycle_close', { workId, branchId }),
  runCycleClose: (workId: string, branchId: string) => call<ReviewStage>('run_cycle_close', { workId, branchId }),
  decideCycleClose: (workId: string, branchId: string, id: string, choice: CloseDecision) =>
    call<void>('decide_cycle_close', { workId, branchId, id, choice }),
  finishCycleClose: (workId: string, branchId: string) => call<void>('finish_cycle_close', { workId, branchId }),
  /** Asks the main window to show its Connections screen: Settings is another window, so it says so with an event. */
  openConnectionsScreen: () => emit('open-connections'),
  /** Calls `handler` each time Settings asks for the Connections screen. Returns how to stop. */
  onOpenConnections: (handler: () => void): Promise<() => void> => listen('open-connections', () => handler()),
  /** Asks the main window to prepare the editorial team in its open work: Settings is another window, so it says so with an event. */
  askToPrepareTeam: () => emit('prepare-team'),
  /** Calls `handler` each time Settings asks the main window to prepare the team. Returns how to stop. */
  onPrepareTeamRequest: (handler: () => void): Promise<() => void> => listen('prepare-team', () => handler()),
  /** What the main window answers to «prepare-team»: it started, no work (or no part) is open, or it cannot start now. */
  answerPrepareTeam: (answer: PrepareTeamAnswer) => emit('prepare-team-answer', answer),
  onPrepareTeamAnswer: (handler: (answer: PrepareTeamAnswer) => void): Promise<() => void> =>
    listen<PrepareTeamAnswer>('prepare-team-answer', (event) => handler(event.payload)),
  /** The skills in the author space, each with the mode the author gave it. */
  skills: () => call<SkillInfo[]>('skills'),
  setSkillMode: (name: string, mode: SkillMode) => call<void>('set_skill_mode', { name, mode }),
  setSkillHidden: (name: string, hidden: boolean) => call<void>('set_skill_hidden', { name, hidden }),
  onCommentCreated: (handler: (change: CommentCreated) => void): Promise<() => void> =>
    listen<CommentCreated>('comment-created', (event) => handler(event.payload)),
  // «Preparar para la vista»: the marks a document's view recognises, proposed by the AI paragraph by paragraph.
  /** How many paragraphs of a document carry no mark its view recognises. Nothing is asked of the AI. */
  viewMarksReading: (document: ViewDocument) => call<ViewMarksReading>('view_marks_reading', { document }),
  /** Asks the AI for the marks a document's paragraphs lack, and waits for it. */
  runViewMarks: (document: ViewDocument) => call<ViewMarksOutcome>('run_view_marks', { document }),
  /** Stops the run that is proposing marks; what it already proposed stays. */
  stopViewMarks: () => call<void>('stop_view_marks'),
  /** The paragraphs the AI proposed for a document and the author has not decided. */
  paragraphProposals: (document: ViewDocument) => call<ParagraphProposal[]>('paragraph_proposals', { document }),
  /** Writes a proposed paragraph in its document, over the revision it was read at. */
  acceptParagraphProposal: (document: ViewDocument, id: string) => call<void>('accept_paragraph_proposal', { document, id }),
  /** Sets a proposed paragraph aside; it is not offered again for the same text. */
  dismissParagraphProposal: (document: ViewDocument, id: string) => call<void>('dismiss_paragraph_proposal', { document, id }),
  // The Tono's and the guide's views (DocTono, DocGuia): the AI's example of one head, and the guide's own changes.
  /** Asks the AI for one example paragraph of the head of the Tono at `block`, and waits for it. */
  runHeadExample: (document: ViewDocument, block: number) => call<ViewMarksOutcome>('run_head_example', { document, block }),
};
