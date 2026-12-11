// The one typed client of the engine: the only place that calls `invoke` or listens to an engine event.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  IgnoreEdit,
  IgnoredWords,
  UnknownNameCard,
  AddedBranch,
  AddOption,
  ApiError,
  Appearance,
  DictationSettings,
  Model,
  ModelSettings,
  Task,
  TextSettings,
  LayoutSettings,
  BlockEdit,
  BranchView,
  BranchMove,
  ChatAction, UndoScope,
  ChatRequest,
  ChatUpdate,
  Conversation,
  DraftAction,
  DraftState,
  DraftUpdate,
  MovedBranch,
  NamedOutcome,
  PracticeGuide,
  SpaceDocument,
  SpaceDocumentView,
  TreeEdit,
  Preparation,
  CopyReceipt,
  ClaudeStatus,
  CloseDecision,
  CodexStatus,
  CycleClose,
  CommentAction,
  CommentCard,
  CommentCreated,
  CommentEditState,
  CommentPlacement,
  CommentReceipt,
  DictationEvent,
  DictationModel,
  ErrorCode,
  BibleKind,
  ConflictChoice,
  ConflictTexts,
  FileDecision,
  GroupDecision,
  GroupKind,
  Migration,
  MigrationOffer,
  MigrationProblem,
  MapView,
  Timeline,
  NewRelation,
  RootFill,
  RootKnowledge,
  RootProposals,
  HealthFinding,
  MentionDraft,
  MetricsDraft,
  MentionMark,
  MentionParagraph,
  PreviewRoot,
  RootMentions,
  NormReport,
  OutsideChange,
  PlannedReceipt,
  PublishInfo,
  PublishReceipt,
  Resume,
  DiscussionRequest,
  ReviewProgress,
  ReviewSelection,
  ReviewStage,
  RootCatalogue,
  RootEdits,
  RootSummary,
  RootView,
  SaveReceipt,
  RevealTarget,
  SpaceStatus,
  SystemPane,
  CreatedTree,
  FolderPreview,
  NewTreeOptions,
  SpaceChoice,
  TreeDraft,
  TreeReply,
  ListenSettings,
  SpeechControl,
  SpeechEvent,
  SpeechVoice,
  SpellingCheck,
  SpellingEdit,
  SpellingParagraph,
  SpellingSettings,
  VersionList,
  VersionText,
  VoiceView,
  WorkMetrics,
  WorkView,
} from './bindings';

const ERROR_CODES: readonly ErrorCode[] = ['notASpace', 'notFound', 'externalEditConflict', 'saveFailed', 'staleComment', 'folderTaken', 'invalid', 'io'];

/** What the engine refused, with the stable code the interface switches on. */
export class EngineError extends Error {
  constructor(
    readonly code: ErrorCode,
    readonly detail: string | null,
  ) {
    super(detail ? `${code}: ${detail}` : code);
    this.name = 'EngineError';
  }
}

function isApiError(value: unknown): value is ApiError {
  if (typeof value !== 'object' || value === null || !('code' in value)) return false;
  return ERROR_CODES.includes((value as { code: ErrorCode }).code);
}

function toEngineError(raw: unknown): EngineError {
  if (isApiError(raw)) return new EngineError(raw.code, raw.detail ?? null);
  return new EngineError('io', raw instanceof Error ? raw.message : String(raw));
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (raw) {
    throw toEngineError(raw);
  }
}

// Keep Stop, Pause and Speak in order even when their IPC replies are asynchronous.
let speechQueue = Promise.resolve();

function speechControl(control: SpeechControl): Promise<void> {
  const request = speechQueue.then(() => call<void>('speech_control', { control }));
  speechQueue = request.catch(() => undefined);
  return request;
}

export const client = {
  draftState: (workId: string, branchId: string) => call<DraftState>('draft_state', { workId, branchId }),
  draftDirection: (workId: string, branchId: string) => call<string>('draft_direction', { workId, branchId }),
  draftAction: (workId: string, branchId: string, action: DraftAction) =>
    call<DraftState>('draft_action', { workId, branchId, action }),
  onDraftUpdated: (handler: (update: DraftUpdate) => void) =>
    listen<DraftUpdate>('draft-updated', ({ payload }) => handler(payload)),
  spellingSettings: (edit: SpellingEdit | null = null) => call<SpellingSettings>('spelling_settings', { edit }),
  onSpellingSettingsChanged: (handler: () => void): Promise<() => void> => listen('spelling-settings-changed', () => handler()),
  spellingSuggestions: (word: string) => call<string[]>('spelling_suggestions', { word }),
  ignoreSpelling: (workId: string, edit: IgnoreEdit) => call<IgnoredWords>('ignore_spelling', { workId, edit }),
  unknownNames: (workId: string, branchId: string, flagged: string[]) =>
    call<UnknownNameCard[]>('unknown_names', { workId, branchId, flagged }),
  crutchWords: (next: string[] | null = null) => call<string[]>('crutch_words', { next }),
  checkSpelling: (workId: string, paragraphs: SpellingParagraph[]) =>
    call<SpellingCheck>('check_spelling', { workId, paragraphs }),
  claudeStatus: () => call<ClaudeStatus>('claude_status'),
  claudeAuth: (signIn: boolean) => call<ClaudeStatus>('claude_auth', { signIn }),
  cancelClaudeAuth: () => call<void>('cancel_claude_auth'),
  claudeSetup: () => call<void>('claude_setup'),
  codexConnection: (login: boolean) => call<CodexStatus>('codex_connection', { login }),
  cancelCodexLogin: () => call<void>('cancel_codex_login'),
  startConsistency: (workId: string, branchId: string, revision: string) =>
    call<void>('start_consistency', { workId, branchId, revision }),
  startCopyedit: (workId: string, branchId: string, revision: string) =>
    call<void>('start_copyedit', { workId, branchId, revision }),
  startReview: (branch: { workId: string, branchId: string }, lenses: string[], selection: ReviewSelection | null, model: Model | null = null) =>
    call<void>('start_review', { ...branch, lenses, selection, model }),
  discussComment: (workId: string, branchId: string, request: DiscussionRequest) =>
    call<void>('discuss_comment', { workId, branchId, request }),
  cancelReview: () => call<void>('cancel_review'),
  onReviewProgress: (handler: (progress: ReviewProgress) => void): Promise<() => void> =>
    listen<ReviewProgress>('review-progress', (event) => handler(event.payload)),
  conversations: (workId: string) => call<Conversation[]>('conversations', { workId }),
  startChat: (workId: string, request: ChatRequest) => call<string>('start_chat', { workId, request }),
  stopChat: (workId: string, conversationId: string) => call<void>('stop_chat', { workId, conversationId }),
  undoProposal: (workId: string, scope: UndoScope, proposalId: string) =>
    call<void>('undo_proposal', { workId, scope, proposalId }),
  decideChat: (workId: string, conversationId: string, proposalId: string, action: ChatAction) =>
    call<Conversation>('decide_chat', { workId, conversationId, proposalId, action }),
  onChatUpdated: (handler: (update: ChatUpdate) => void): Promise<() => void> =>
    listen<ChatUpdate>('chat-updated', (event) => handler(event.payload)),
  listenSettings: (next: ListenSettings | null = null) => call<ListenSettings>('listen_settings', { next }),
  speechVoices: () => call<SpeechVoice[]>('speech_voices'),
  speechControl,
  onSpeech: (handler: (event: SpeechEvent) => void): Promise<() => void> =>
    listen<SpeechEvent>('speech-phase', (event) => handler(event.payload)),
  defaultAuthorFolder: () => call<string | null>('default_author_folder'),
  pickAuthorFolder: () => call<string | null>('pick_author_folder'),
  previewSpace: (folder: string) => call<FolderPreview>('preview_space', { folder }),
  chooseSpace: (choice: SpaceChoice) => call<SpaceStatus>('choose_space', { choice }),
  createSpaceHere: () => call<SpaceStatus>('create_space_here'),
  locateMissingWork: (id: string, folder: string) => call<void>('locate_missing_work', { id, folder }),
  forgetMissingWork: (id: string) => call<void>('forget_missing_work', { id }),
  startVersions: () => call<SpaceStatus>('start_versions'),
  declineVersions: () => call<SpaceStatus>('decline_versions'),
  practiceGuide: () => call<PracticeGuide>('practice_guide'),
  newTreeOptions: () => call<NewTreeOptions>('new_tree_options'),
  saveTreeDraft: (draft: TreeDraft) => call<void>('save_tree_draft', { draft }),
  discardTreeDraft: (id: string) => call<void>('discard_tree_draft', { id }),
  discussTree: (draft: TreeDraft, question: string) => call<TreeReply>('discuss_tree', { draft, question }),
  createTree: (draft: TreeDraft) => call<CreatedTree>('create_tree', { draft }),
  dictationSettings: (next: DictationSettings | null = null) => call<DictationSettings>('dictation_settings', { next }),
  onDictationSettings: (handler: (settings: DictationSettings) => void): Promise<() => void> =>
    listen<DictationSettings>('dictation-settings', (event) => handler(event.payload)),
  dictationModel: () => call<DictationModel>('dictation_model'),
  dictationDownload: () => call<void>('dictation_download'),
  dictationPause: () => call<void>('dictation_pause'),
  dictationRemove: () => call<void>('dictation_remove'),
  dictationStart: () => call<void>('dictation_start'),
  dictationStop: () => call<void>('dictation_stop'),
  onDictationModel: (handler: (model: DictationModel) => void): Promise<() => void> =>
    listen<DictationModel>('dictation-model', (event) => handler(event.payload)),
  onDictation: (handler: (event: DictationEvent) => void): Promise<() => void> =>
    listen<DictationEvent>('dictation', (event) => handler(event.payload)),
  spaceStatus: () => call<SpaceStatus>('space_status'),
  // The text is saved, or there was none: the app may close.
  confirmClose: () => call<void>('confirm_close'),
  openWork: (workId: string) => call<WorkView>('open_work', { workId }),
  serveWork: (workId: string) => call<void>('serve_work', { workId }),
  // What opening the work offers to pick up: "Dónde estamos" and the branch whose file changed last. Nothing is opened.
  resume: (workId: string) => call<Resume>('resume', { workId }),
  // The app's clock, in seconds since 1970: the system's, or the one a debug build was told to read.
  clockNow: () => call<number>('clock_now'),
  closeWork: () => call<void>('close_work'),
  workMap: (workId: string, group: string | null, current: string | null) => call<MapView>('work_map', { workId, group, current }),
  workTimeline: (workId: string, group: string | null, current: string | null) => call<Timeline>('work_timeline', { workId, group, current }),
  // Puts an event whose words do not place it before another event (or last), writing its order in its own file.
  arrangeEvent: (workId: string, eventId: string, base: string, before: string | null) => call<Timeline>('arrange_event', { workId, eventId, base, before }),
  listRoots: (workId: string) => call<RootCatalogue>('list_roots', { workId }),
  openRoot: (workId: string, rootId: string) => call<RootView>('open_root', { workId, rootId }),
  branchMentions: (workId: string, branchId: string, paragraphs: readonly MentionParagraph[]) =>
    call<MentionMark[]>('branch_mentions', { workId, branchId, paragraphs }),
  mentionPreview: (workId: string, rootId: string) => call<PreviewRoot>('mention_preview', { workId, rootId }),
  workMetrics: (workId: string, draft: MetricsDraft | null): Promise<WorkMetrics> => call<WorkMetrics>('work_metrics', { workId, draft }),
  projectHealth: (workId: string): Promise<HealthFinding[]> => call<HealthFinding[]>('project_health', { workId }),
  liveHealth: (claude: ClaudeStatus, codex: CodexStatus, model: DictationModel): Promise<HealthFinding[]> =>
    call<HealthFinding[]>('live_health', { claude, codex, model }),
  rebuildIndex: (workId: string) => call<void>('rebuild_index', { workId }),
  resolveAlias: (workId: string, alias: string, keep: string) => call<void>('resolve_alias', { workId, alias, keep }),
  recoverFile: (workId: string, path: string) => call<void>('recover_file', { workId, path }),
  codexSetup: () => call<void>('codex_setup'),
  /** Asks the main window to open a root, from the Settings window. */
  showRootInMain: (workId: string, rootId: string) => call<void>('show_root_in_main', { workId, rootId }),
  onOpenRootRequest: (handler: (request: { workId: string; rootId: string }) => void): Promise<() => void> =>
    listen<{ workId: string; rootId: string }>('open-root', (event) => handler(event.payload)),

  rootMentions: (workId: string, rootId: string, draft: MentionDraft | null = null) =>
    call<RootMentions>('root_mentions', { workId, rootId, draft }),
  dismissMention: (workId: string, branchId: string, revision: string, mark: MentionMark) =>
    call<void>('dismiss_mention', { workId, branchId, revision, mark }),
  previewRoot: (workId: string, typeId: string, name: string, groupId: string | null) => call<string>('preview_root', { workId, typeId, name, groupId }),
  createRoot: (workId: string, typeId: string, name: string, groupId: string | null) => call<RootView>('create_root', { workId, typeId, name, groupId }),
  renameRoot: (workId: string, rootId: string, base: string, name: string) => call<RootView>('rename_root', { workId, rootId, base, name }),
  createRelation: (workId: string, first: string, second: string, label: string) =>
    call<NewRelation>('create_relation', { workId, first, second, label }),
  deprecateRoot: (workId: string, rootId: string, base: string, replacement: string | null) =>
    call<RootView>('deprecate_root', { workId, rootId, base, replacement }),
  reactivateRoot: (workId: string, rootId: string, base: string) => call<RootView>('reactivate_root', { workId, rootId, base }),
  setRootType: (workId: string, rootId: string, base: string, typeId: string) =>
    call<RootView>('set_root_type', { workId, rootId, base, typeId }),
  fillRoot: (workId: string, typeId: string, name: string) => call<RootFill>('fill_root', { workId, typeId, name }),
  rootProposals: (workId: string, rootId: string) => call<RootProposals>('root_proposals', { workId, rootId }),
  rootKnowledge: (workId: string, rootId: string) => call<RootKnowledge[]>('root_knowledge', { workId, rootId }),
  createRootGroup: (workId: string, typeId: string, name: string) => call<void>('create_root_group', { workId, typeId, name }),
  reorderRoots: (workId: string, order: [string, string][]) =>
    call<RootSummary[]>('reorder_roots', { workId, order }),
  moveRootToGroup: (workId: string, root: Pick<RootSummary, 'typeId' | 'id'>, groupId: string, base: string) =>
    call<RootView>('move_root_to_group', { workId, typeId: root.typeId, rootId: root.id, groupId, base }),
  saveRoot: (workId: string, rootId: string, base: string, changes: RootEdits) =>
    call<RootView>('save_root', { workId, rootId, base, changes }),
  openBranch: (workId: string, branchId: string) => call<BranchView>('open_branch', { workId, branchId }),
  // Reads the file as it is now without making it the open one: the version that came from outside.
  peekBranch: (workId: string, branchId: string) => call<BranchView>('peek_branch', { workId, branchId }),
  branchComments: (workId: string, branchId: string, revision: string) =>
    call<CommentCard[]>('branch_comments', { workId, branchId, revision }),
  // `base` is the editor's revision, or the outside revision the author chose to replace.
  saveBranch: (workId: string, branchId: string, blocks: readonly BlockEdit[], target: { base: string; keepMine?: boolean; review: CommentEditState }) =>
    call<SaveReceipt>('save_branch', { workId, branchId, blocks, base: target.base, keepMine: target.keepMine ?? false, review: target.review }),
  commentAction: (workId: string, branchId: string, revision: string, action: CommentAction) =>
    call<CommentReceipt>('comment_action', { workId, branchId, revision, action }),
  copyForPublishing: (workId: string, branchId: string, revision: string) =>
    call<CopyReceipt>('copy_for_publishing', { workId, branchId, revision }),
  // The norm check reads the branch as saved; the fix splices only the slips over the bytes it read.
  checkNorm: (workId: string, branchId: string) => call<NormReport>('check_norm', { workId, branchId }),
  fixNorm: (workId: string, branchId: string, base: string, placements: CommentPlacement[]) =>
    call<SaveReceipt>('fix_norm', { workId, branchId, base, placements }),
  addOptions: (workId: string, aroundId: string | null) => call<AddOption[]>('add_options', { workId, aroundId }),
  // Without a parent the branch goes at the top of the work.
  setFocusChrome: (focused: boolean) => call<void>('set_focus_chrome', { focused }),
  moveBranch: (workId: string, branchId: string, action: BranchMove) =>
    call<MovedBranch>('move_branch', { workId, branchId, action }),
  /** Gives a branch a name of the author's own; no name takes it away. */
  renameBranch: (workId: string, branchId: string, name: string | null) =>
    call<TreeEdit>('rename_branch', { workId, branchId, name }),
  /** Takes a branch that is not published out of the tree: its file stays where it is. */
  archiveBranch: (workId: string, branchId: string) => call<TreeEdit>('archive_branch', { workId, branchId }),
  restoreBranch: (workId: string, branchId: string) => call<TreeEdit>('restore_branch', { workId, branchId }),
  /** Records the branch as it is saved as a version with the author's name. */
  saveNamedVersion: (workId: string, branchId: string, name: string) =>
    call<NamedOutcome>('save_named_version', { workId, branchId, name }),
  /** Keeps what the author typed and has not saved as a version, without writing the file. */
  keepUnsavedText: (workId: string, branchId: string, blocks: BlockEdit[]) =>
    call<boolean>('keep_unsaved_text', { workId, branchId, blocks }),
  /** Tells the macOS menu which of its actions the screen can do now. */
  setMenuState: (enabled: string[]) => call<void>('set_menu_state', { enabled }),
  /** The items of the macOS menu with whether each is available now. */
  menuState: () => call<[string, boolean][]>('menu_state'),
  /** Calls `handler` with the action the author chose in the macOS menu. Returns how to stop. */
  onAppMenu: (handler: (action: string) => void): Promise<() => void> =>
    listen<string>('app-menu', (event) => handler(event.payload)),
  /** What the author practises now, read from the practice guide. */
  /** A document the author keeps in the space itself, outside any work: the practice guide or its log. */
  openSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('open_space_document', { document }),
  saveSpaceDocument: (document: SpaceDocument, text: string, base: string) =>
    call<SpaceDocumentView>('save_space_document', { document, text, base }),
  createSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('create_space_document', { document }),
  branchPreparation: (workId: string, branchId: string) =>
    call<Preparation | null>('branch_preparation', { workId, branchId }),
  addBranch: (workId: string, parentId: string | null, level: string) => call<AddedBranch>('add_branch', { workId, parentId, level }),
  // When the open branch's file last changed, and the versions that changed it, newest first.
  rootVersions: (workId: string, rootId: string) => call<VersionList>('root_versions', { workId, rootId }),
  branchVersions: (workId: string, branchId: string) => call<VersionList>('branch_versions', { workId, branchId }),
  // A version of the open branch as blocks, to be read without editing.
  versionText: (workId: string, branchId: string, versionId: string) => call<VersionText>('version_text', { workId, branchId, versionId }),
  // Puts a version's exact bytes back into the open branch's file and records the result as a new version.
  restoreVersion: (workId: string, branchId: string, versionId: string) => call<BranchView>('restore_version', { workId, branchId, versionId }),
  /** Calls `handler` each time the engine records a version in the author space. Returns how to stop. */
  onVersionsChanged: (handler: () => void): Promise<() => void> => listen('versions-changed', () => handler()),
  cycleClose: (workId: string, branchId: string) => call<CycleClose>('cycle_close', { workId, branchId }),
  runCycleClose: (workId: string, branchId: string) => call<ReviewStage>('run_cycle_close', { workId, branchId }),
  decideCycleClose: (workId: string, branchId: string, id: string, choice: CloseDecision) =>
    call<void>('decide_cycle_close', { workId, branchId, id, choice }),
  finishCycleClose: (workId: string, branchId: string) => call<void>('finish_cycle_close', { workId, branchId }),
  migrationOffers: () => call<MigrationOffer[]>('migration_offers'),
  migration: (folder: string) => call<Migration>('migration', { folder }),
  /** Asks the AI for the proposal and waits for the run to end. */
  runMigrationProposal: (folder: string) => call<ReviewStage>('run_migration_proposal', { folder }),
  decideMigrationGroup: (folder: string, kind: GroupKind, decision: GroupDecision) =>
    call<void>('decide_migration_group', { folder, kind, decision }),
  decideMigrationFile: (folder: string, path: string, decision: FileDecision | null) =>
    call<void>('decide_migration_file', { folder, path, decision }),
  decideMigrationConflict: (folder: string, path: string, choice: ConflictChoice | null) =>
    call<void>('decide_migration_conflict', { folder, path, choice }),
  setMigrationKind: (folder: string, id: string, kind: BibleKind) => call<void>('set_migration_kind', { folder, id, kind }),
  setMigrationPublished: (folder: string, id: string, day: string | null) =>
    call<void>('set_migration_published', { folder, id, day }),
  setMigrationTitle: (folder: string, title: string) => call<void>('set_migration_title', { folder, title }),
  migrationConflictTexts: (folder: string, path: string) => call<ConflictTexts>('migration_conflict_texts', { folder, path }),
  correctMigrationItem: (folder: string, id: string, name: string, label: string | null) =>
    call<void>('correct_migration_item', { folder, id, name, label }),
  applyMigration: (folder: string) => call<MigrationProblem | null>('apply_migration', { folder }),
  undoMigration: (folder: string) => call<string[]>('undo_migration', { folder }),
  /** Calls `handler` each time the conversion of a folder made progress, ended or was undone. */
  onMigrationChanged: (handler: (folder: string) => void): Promise<() => void> =>
    listen<string>('migration-changed', (event) => handler(event.payload)),
  /** The author's voice, shared across their works. */
  voice: () => call<VoiceView>('voice'),
  /** Turns "Polish my voice" on or off. */
  setVoicePolish: (polish: boolean) => call<boolean>('set_voice_polish', { polish }),
  /** Marks a passage of a branch as "this is it" for the ideal voice. */
  markVoice: (workId: string, branchId: string, quote: string) => call<void>('mark_voice', { workId, branchId, quote }),
  /** Edits the current voice's traits (`ideal` false) or what the ideal voice declares (`ideal` true) by hand. */
  editVoice: (ideal: boolean, text: string) => call<void>('edit_voice', { ideal, text }),
  /** The appearance the space is shown in, or the one it is changed to. */
  appearance: (next: Appearance | null = null) => call<Appearance>('appearance', { next }),
  /** Calls `handler` each time the space's appearance is chosen, in this window or another. Returns how to stop. */
  onAppearanceChanged: (handler: (appearance: Appearance) => void): Promise<() => void> =>
    listen<Appearance>('appearance-changed', (event) => handler(event.payload)),
  // The branch's front matter gets the planned day, or loses its line: nothing else is written.
  setBranchPlanned: (workId: string, branchId: string, planned: string | null, base: string) =>
    call<PlannedReceipt>('set_branch_planned', { workId, branchId, planned, base }),
  /** Opens the Settings window beside this one, or brings it to the front when it is open. */
  openSettings: () => call<void>('open_settings'),
  /** The model of each task and the models that are connected now. */
  models: () => call<ModelSettings>('models'),
  chooseModel: (task: Task, model: Model) => call<void>('choose_model', { task, model }),
  /** How the text looks, or what it is changed to. */
  textSettings: (next: TextSettings | null = null) => call<TextSettings>('text_settings', { next }),
  /** Calls `handler` each time the text's look is chosen, in this window or another. Returns how to stop. */
  onTextChanged: (handler: (text: TextSettings) => void): Promise<() => void> =>
    listen<TextSettings>('text-changed', (event) => handler(event.payload)),
  /** The widths of the workspace's side columns, or what they are changed to. */
  layoutSettings: (next: LayoutSettings | null = null) => call<LayoutSettings>('layout_settings', { next }),
  spaceFolder: () => call<string>('space_folder'),
  keepsVersions: () => call<boolean>('keeps_versions'),
  /** Shows what the target names in the Finder. The engine resolves the path: the UI names the target and never builds one. */
  revealInFinder: (target: RevealTarget) => call<void>('reveal_in_finder', { target }),
  /** Opens what the target names in the program the Mac assigns to it. */
  openInDefaultApp: (target: RevealTarget) => call<void>('open_in_default_app', { target }),
  /** Takes the author to a page of System Settings. */
  openSystemSettings: (pane: SystemPane) => call<void>('open_system_settings', { pane }),
  /** Asks for another folder and opens it as the author space; null when the author cancels. */
  changeSpace: (folder: string) => call<SpaceStatus>('change_space', { folder }),
  /** Calls `handler` each time another folder becomes the author space. Returns how to stop. */
  onSpaceChanged: (handler: () => void): Promise<() => void> => listen('space-changed', () => handler()),
  publishInfo: (workId: string, branchId: string) => call<PublishInfo>('publish_info', { workId, branchId }),
  publishBranch: (workId: string, branchId: string, target: { edits: readonly BlockEdit[] | null; base: string; review: CommentEditState | null }) =>
    call<PublishReceipt>('publish_branch', { workId, branchId, blocks: target.edits, base: target.base, review: target.review }),
  /** Calls `handler` each time the window or the app is asked to close. Returns how to stop. */
  onCloseRequested: (handler: () => void): Promise<() => void> => listen('close-requested', () => handler()),
  /** Calls `handler` each time the engine sees the open branch change on disk. Returns how to stop. */
  onBranchChangedOutside: (handler: (change: OutsideChange) => void): Promise<() => void> =>
    listen<OutsideChange>('branch-changed-outside', (event) => handler(event.payload)),
  onMentionRulesChanged: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('mention-rules-changed', (event) => handler(event.payload)),
  onGraphChanged: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('graph-changed', (event) => handler(event.payload)),
  onCommentCreated: (handler: (change: CommentCreated) => void): Promise<() => void> =>
    listen<CommentCreated>('comment-created', (event) => handler(event.payload)),
};
