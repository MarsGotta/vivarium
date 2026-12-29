// The one typed client of the engine: the only place that calls `invoke` or listens to an engine event.
import { invoke } from '@tauri-apps/api/core';
import { emit as tauriEmit, listen as tauriListen, type EventCallback, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { noticed } from './noticed';
import type {
  ScreenTrouble,
  CloudAnswer, CloudChangeDetail, CloudConnect, CloudDay, CloudDeletedTree, CloudFile, CloudOutcome, CloudStatus, Discoveries, DiscoveryChange,
  DiscoveryReceipt, GithubCopies, GithubCreate, GithubPage, GithubSignIn, EditAction, LookUpIn, PasteOffer, WordEntry, SpeciesEdit, SpeciesLevel } from './bindings';
import type {
  AdditionOptions,
  AdditionOutcome,
  AdditionRequest,
  AdditionSource,
  AdditionTarget,
  NewRootRequest,
  PartAddition,
  RootFact,
  PropertyChange,
  RootProperties,
  RootPageData,
  UsedProperty,
  RemovedProperty,
  TemplateView,
  SpeciesView,
  TemplatePropertyEdit,
  TemplateSwitch,
  HoldsPreview,
  TemplatePlace,
  WhoKnows,
  DecisionMark, Deliveries, DeliveryMove, MarkedEntry, Undoable,
  OutlineMoveCheck,
  OutlineChange,
  OutlineReceipt,
  OutlineNaming,
  MapEdgeDetail,
  PreferenceEdit,
  PreferencesView,
  StyleCapsView,
  StyleReport,
  IgnoreEdit,
  IgnoredWords,
  UnknownNameCard,
  KnowledgeView,
  Notebook,
  NotebookEdit,
  NoteDraft,
  NotePage,
  NotebookEntry,
  OutlinePerson,
  RootRelation,
  OutlineReference,
  OutlineStructure,
  PlotDecision,
  DecisionReport,
  RetiredFinding,
  RetiredPlace,
  LinkFile,
  LinkRepairText,
  PlaceKind,
  VoiceSkillReceipt,
  SceneSuggestions,
  PresenceChoice,
  PresencePreview,
  PresenceProposal,
  PresenceScope,
  StoryWarning,
  AddedBranch,
  AddOption,
  ApiError,
  Appearance,
  DictationSettings,
  LastReading,
  ModelCatalogue,
  ModelSettings,
  TextSettings,
  LayoutSettings,
  SkillInfo,
  SkillMode,
  AgentContext,
  RootContext,
  RootMediaEdit,
  TrayDecision,
  TrayItem,
  TrayOffer,
  AgentDocument,
  AgentDocumentView,
  AgentLayer,
  Task,
  TaskRoute,
  Effort,
  MemoryView,
  BlockEdit,
  BranchView,
  BranchMove,
  ChatAction, UndoScope,
  ChatRequest,
  ChatUpdate,
  Conversation,
  ConversationChange,
  DraftAction,
  DraftState,
  DraftUpdate,
  MovedBranch,
  NamedOutcome,
  PracticeGuide,
  SpaceDocument,
  SpaceDocumentView,
  TreeEdit,
  TypeInfo,
  WorkTypes,
  Preparation,
  CopyReceipt,
  DeletedFile,
  ClaudeStatus,
  HubView,
  CloseDecision,
  CloseProposal,
  CodexStatus,
  CycleClose,
  CanonDocument,
  CanonDocumentView,
  MaterialPreview,
  MaterialUse,
  CanonSearch,
  CanonSearchQuery,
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
  ArchivedReceipt,
  MapPin,
  MapView,
  Timeline,
  Calendar,
  OutputsReceipt,
  BookChoice,
  BookReceipt,
  BookChange,
  BookSummary,
  Understanding,
  PublicationChange,
  StateReceipt,
  UnlockReceipt,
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
  RelationScenes,
  RootMentions,
  NormReport,
  NormSlip,
  OutsideChange,
  OutsideNotice,
  OutsidePassage,
  PlannedReceipt,
  PointOfView,
  PointOfViewReceipt,
  SceneAction,
  SceneList,
  StoryFunctions,
  StorySetups,
  SearchArea,
  SearchPage,
  SearchRecheck,
  SearchReport,
  SearchResult,
  SceneReceipt,
  PublishInfo,
  PartCoverReceipt,
  PartCoverView,
  PublishReceipt,
  Resume,
  DiscussionRequest,
  ReadingRequest,
  ReviewProgress,
  ReviewStage,
  SecondReadingRequest,
  SecondReadingRun,
  SecondReadingSkip,
  SecondReadingState,
  SecondReadingTrigger,
  RootCatalogue,
  RootEdits, RootFieldEdit,
  RootSummary,
  RootView,
  SaveReceipt,
  RevealTarget,
  SpacePlan,
  SpaceStatus,
  SystemPane,
  CreatedTree,
  ComeIn,
  FolderOffer,
  FolderPreview,
  LibraryOrder,
  NewTreeOptions,
  PickedFolder,
  TreeState,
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
  VoiceAction, VoiceSentence, VoiceVersion, VoiceView,
  WorkMetrics,
  AsideChange,
  WorkView,
  WorkViews,
} from './bindings';
import type { DocumentViewAction, DocumentViewData, DocumentViewReceipt } from './bindings';
import type { WhereWeAreView } from './bindings';
import type { ParagraphProposal, ViewDocument, ViewMarksOutcome, ViewMarksReading } from './bindings';
import type { GuideViewAction } from './bindings';

/** What the main window says to Settings when it is asked to prepare the team. */
export type PrepareTeamAnswer = 'started' | 'noWork' | 'blocked';

const ERROR_CODES: readonly ErrorCode[] = ['notASpace', 'notFound', 'externalEditConflict', 'saveFailed', 'staleComment', 'folderTaken', 'locked', 'busy', 'invalid', 'io', 'mediaHeic', 'mediaUnsupported', 'mediaTooBig'];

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

/** Hands a line to the record of errors. When even that fails there is nowhere left to say it. */
function noteTrouble(trouble: ScreenTrouble): void {
  void invoke('note_trouble', { trouble })?.catch(() => undefined);
}

const noticing = { tell: noteTrouble, refusal: toEngineError };

function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return noticed(command, args, () => invoke<T>(command, args), noticing);
}

/** As `listen` of Tauri: a screen that could not be subscribed would hear nothing, and the record says so. */
function listen<T>(event: string, handler: EventCallback<T>): Promise<UnlistenFn> {
  return noticed(`listen:${event}`, undefined, () => tauriListen<T>(event, handler), noticing);
}

/** As `emit` of Tauri, noticed the same way: what one window says to another. */
function emit(event: string, payload?: unknown): Promise<void> {
  return noticed(`emit:${event}`, undefined, () => tauriEmit(event, payload), noticing);
}

/**
 * Hands the engine the bytes of a file to copy in beside a document. The bytes travel as the raw body of the
 * request, and who it is for and what it was called as headers, so a film does not pass through JSON.
 * Resolves with the file's path relative to the document, as a link in it writes it.
 */
async function importMedia(workId: string | null, owner: string, name: string, bytes: Uint8Array): Promise<string> {
  return sendFile('import_media', { workId, owner, name }, bytes);
}

/** As `importMedia`, for a file of any format: it is only kept beside the document and linked, never opened. */
async function importAttachment(workId: string | null, owner: string, name: string, bytes: Uint8Array): Promise<string> {
  return sendFile('import_attachment', { workId, owner, name }, bytes);
}

async function sendFile(command: 'import_media' | 'import_attachment', file: { workId: string | null; owner: string; name: string }, bytes: Uint8Array): Promise<string> {
  const { workId, owner, name } = file;
  const headers = { 'x-vivarium-owner': encodeURIComponent(owner), 'x-vivarium-name': encodeURIComponent(name) };
  const sent = workId ? { ...headers, 'x-vivarium-work': encodeURIComponent(workId) } : headers;
  return noticed(command, { workId, owner }, () => invoke<string>(command, bytes, { headers: sent }), noticing);
}

/** Hands the engine the bytes of a picture for a part's header: copied in beside the part, in its folder of pictures. Resolves with its path relative to the part. */
async function importPartCover(workId: string, partId: string, name: string, bytes: Uint8Array): Promise<string> {
  const headers = { 'x-vivarium-work': encodeURIComponent(workId), 'x-vivarium-owner': encodeURIComponent(partId), 'x-vivarium-name': encodeURIComponent(name) };
  return noticed('import_part_cover', { workId, partId }, () => invoke<string>('import_part_cover', bytes, { headers }), noticing);
}

// Keep Stop, Pause and Speak in order even when their IPC replies are asynchronous.
let speechQueue = Promise.resolve();

function speechControl(control: SpeechControl): Promise<void> {
  const request = speechQueue.then(() => call<void>('speech_control', { control }));
  speechQueue = request.catch(() => undefined);
  return request;
}

/** A form half filled in, as one window of the app hands it to another. */
export interface HandedForm {
  readonly key: string;
  readonly name: string;
  readonly value: unknown;
  readonly begun: unknown;
}

export const client = {
  noteTrouble,
  importMedia,
  importAttachment,
  importPartCover,
  setPartCover: (workId: string, branchId: string, path: string | null, base: string) => call<PartCoverReceipt>('set_part_cover', { workId, branchId, path, base }),
  describePartCover: (workId: string, branchId: string, alt: string, base: string) => call<PartCoverReceipt>('describe_part_cover', { workId, branchId, alt, base }),
  restorePartCover: (workId: string, branchId: string, cover: PartCoverView | null, base: string) => call<PartCoverReceipt>('restore_part_cover', { workId, branchId, cover, base }),
  draftState: (workId: string, branchId: string) => call<DraftState>('draft_state', { workId, branchId }),
  draftDirection: (workId: string, branchId: string) => call<string>('draft_direction', { workId, branchId }),
  draftAction: (workId: string, branchId: string, action: DraftAction) =>
    call<DraftState>('draft_action', { workId, branchId, action }),
  onDraftUpdated: (handler: (update: DraftUpdate) => void) =>
    listen<DraftUpdate>('draft-updated', ({ payload }) => handler(payload)),
  spellingSettings: (edit: SpellingEdit | null = null) => call<SpellingSettings>('spelling_settings', { edit }),
  /** An agent at work, whichever it is, has given a sign of life. */
  onAgentHeard: (handler: () => void): Promise<() => void> => listen('agent-heard', () => handler()),
  onClaudeStandsIn: (handler: () => void): Promise<() => void> => listen('claude-stands-in', () => handler()),
  onSpellingSettingsChanged: (handler: () => void): Promise<() => void> => listen('spelling-settings-changed', () => handler()),
  spellingSuggestions: (word: string) => call<string[]>('spelling_suggestions', { word }),
  ignoreSpelling: (workId: string, edit: IgnoreEdit) => call<IgnoredWords>('ignore_spelling', { workId, edit }),
  // The menu of the text: the Mac's dictionary, and the clipboard where the keyboard is.
  lookUpWord: (word: string) => call<WordEntry | null>('look_up_word', { word }),
  openWord: (word: string, place: LookUpIn) => call<void>('open_word', { word, place }),
  pasteOffer: () => call<PasteOffer>('paste_offer'),
  editText: (action: EditAction) => call<void>('edit_text', { action }),
  unknownNames: (workId: string, branchId: string, flagged: string[]) =>
    call<UnknownNameCard[]>('unknown_names', { workId, branchId, flagged }),
  notebook: (workId: string) => call<Notebook>('notebook', { workId }),
  knowledgeView: (workId: string) => call<KnowledgeView>('knowledge_view', { workId }),
  // «Añadir a una raíz».
  additionOptions: (workId: string, source: AdditionSource) => call<AdditionOptions>('addition_options', { workId, source }),
  additionTarget: (workId: string, rootId: string) => call<AdditionTarget>('addition_target', { workId, rootId }),
  addToRoot: (workId: string, request: AdditionRequest) => call<AdditionOutcome>('add_to_root', { workId, request }),
  createAdditionRoot: (workId: string, request: NewRootRequest) =>
    call<AdditionOutcome>('create_addition_root', { workId, request }),
  undoAddition: (workId: string, id: string) => call<void>('undo_addition', { workId, id }),
  partAdditions: (workId: string, document: string) => call<PartAddition[]>('part_additions', { workId, document }),
  rootFacts: (workId: string, rootId: string) => call<RootFact[]>('root_facts', { workId, rootId }),
  // «Quién sabe qué».
  whoKnows: (workId: string, through: string | null, drafts: boolean) => call<WhoKnows>('who_knows', { workId, through, drafts }),
  // The work in reading order for the Escaleta, and the words of its text that name a branch.
  outlineStructure: (workId: string) => call<OutlineStructure>('outline_structure', { workId }),
  outlineReferences: (workId: string, texts: string[]) =>
    call<OutlineReference[][]>('outline_references', { workId, texts }),
  /** The people a table cell of the Escaleta lists, as stretches to draw as links. */
  outlinePeople: (workId: string, texts: string[]) =>
    call<OutlinePerson[][]>('outline_people', { workId, texts }),
  /** Takes an old note out of the notebook: its file goes, a copy stays in the versions. */
  deleteNotebookEntry: (workId: string, id: string, base: string) =>
    call<void>('delete_notebook_entry', { workId, id, base }),
  createNotebookEntry: (workId: string, kind: string, title: string, about: string | null) =>
    call<NotebookEntry>('create_notebook_entry', { workId, kind, title, about }),
  readNote: (workId: string, id: string) => call<NotePage>('read_note', { workId, id }),
  createNote: (workId: string, title: string, edits: readonly BlockEdit[]) => call<NotePage>('create_note', { workId, title, edits }),
  saveNote: (workId: string, id: string, draft: NoteDraft) => call<NotebookEntry>('save_note', { workId, id, draft }),
  keepBothNotes: (workId: string, id: string, draft: NoteDraft) => call<boolean>('keep_both_notes', { workId, id, draft }),
  saveNotebookEntry: (workId: string, id: string, base: string, edit: NotebookEdit) =>
    call<NotebookEntry>('save_notebook_entry', { workId, id, base, edit }),
  plotDecisions: (workId: string) => call<PlotDecision[]>('plot_decisions', { workId }),
  decisionReport: (workId: string, decisionId: string) => call<DecisionReport>('decision_report', { workId, decisionId }),
  branchRetired: (workId: string, branchId: string) => call<RetiredFinding[]>('branch_retired', { workId, branchId }),
  /** Every text of the work that still tells a version a decision replaced, by document. */
  retiredEverywhere: (workId: string) => call<RetiredPlace[]>('retired_everywhere', { workId }),
  /** Every file of the space with a link to a file or a heading that is not there. */
  brokenLinks: () => call<LinkFile[]>('broken_links'),
  propagation: (workId: string, decisionId: string) => call<CloseProposal[]>('propagation', { workId, decisionId }),
  runPropagation: (workId: string, decisionId: string) => call<ReviewStage>('run_propagation', { workId, decisionId }),
  decidePropagation: (workId: string, decisionId: string, id: string, choice: CloseDecision) =>
    call<void>('decide_propagation', { workId, decisionId, id, choice }),
  crutchWords: (next: string[] | null = null) => call<string[]>('crutch_words', { next }),
  styleCaps: () => call<StyleCapsView>('style_caps'),
  editStyleCaps: (workId: string | null, text: string) => call<StyleCapsView>('edit_style_caps', { workId, text }),
  styleReport: (workId: string, branchId: string) => call<StyleReport>('style_report', { workId, branchId }),
  preferences: () => call<PreferencesView>('preferences'),
  addPreference: (edit: PreferenceEdit) => call<PreferencesView>('add_preference', { edit }),
  editPreference: (id: string, edit: PreferenceEdit) => call<PreferencesView>('edit_preference', { id, edit }),
  removePreference: (id: string) => call<PreferencesView>('remove_preference', { id }),
  decidePreference: (id: string, accept: boolean, scene: string | null) =>
    call<PreferencesView>('decide_preference', { id, accept, scene }),
  checkSpelling: (workId: string | null, paragraphs: SpellingParagraph[]) =>
    call<SpellingCheck>('check_spelling', { workId, paragraphs }),
  hubView: () => call<HubView>('hub_view'),
  hubOpenPairing: () => call<HubView>('hub_open_pairing'),
  hubConfirmPairing: () => call<HubView>('hub_confirm_pairing'),
  hubClosePairing: () => call<HubView>('hub_close_pairing'),
  hubRemoveDevice: (fingerprint: string) => call<HubView>('hub_remove_device', { fingerprint }),
  onHubChanged: (handler: () => void): Promise<() => void> => listen('hub-changed', () => handler()),
  claudeStatus: () => call<ClaudeStatus>('claude_status'),
  claudeAuth: (signIn: boolean) => call<ClaudeStatus>('claude_auth', { signIn }),
  cancelClaudeAuth: () => call<void>('cancel_claude_auth'),
  claudeSetup: () => call<void>('claude_setup'),
  codexConnection: (login: boolean) => call<CodexStatus>('codex_connection', { login }),
  cancelCodexLogin: () => call<void>('cancel_codex_login'),
  stopFill: () => call<void>('stop_fill'),
  startReadings: (workId: string, branchId: string, request: ReadingRequest) =>
    call<void>('start_readings', { workId, branchId, request }),
  // Which readings the author last chose; with `next`, the choice from now on.
  readingChoice: (next: string[] | null = null) => call<string[] | null>('reading_choice', { next }),
  lastReading: (workId: string, branchId: string) => call<LastReading | null>('last_reading', { workId, branchId }),
  discussComment: (workId: string, branchId: string, request: DiscussionRequest) =>
    call<void>('discuss_comment', { workId, branchId, request }),
  cancelReview: () => call<void>('cancel_review'),
  secondReadingSetting: (enabled: boolean | null = null) => call<boolean>('second_reading_setting', { enabled }),
  secondReadingState: (workId: string, branchId: string) => call<SecondReadingState>('second_reading_state', { workId, branchId }),
  // The reading of a part under way, or its last one since the app opened: it asks no program and can be read at every save.
  secondReadingRun: (workId: string, branchId: string) => call<SecondReadingRun | null>('second_reading_run', { workId, branchId }),
  startSecondReading: (workId: string, branchId: string, request: SecondReadingRequest) =>
    call<SecondReadingState>('start_second_reading', { workId, branchId, request }),
  skipSecondReading: (workId: string, branchId: string, reason: SecondReadingSkip, trigger: SecondReadingTrigger) =>
    call<void>('skip_second_reading', { workId, branchId, reason, trigger }),
  // What changed in the open part since she approved it; null when no version keeps that text.
  approvedChanges: (workId: string, branchId: string) => call<OutsidePassage[] | null>('approved_changes', { workId, branchId }),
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
  // How the library is ordered, after choosing `next`.
  libraryOrder: (next: LibraryOrder | null) => call<LibraryOrder>('library_order', { next }),
  setTreeState: (id: string, state: TreeState | null) => call<SpaceStatus>('set_tree_state', { id, state }),
  // `on` is the day it was put away, when that is taken back.
  archiveTree: (id: string, archived: boolean, on: string | null) => call<SpaceStatus>('archive_tree', { id, archived, on }),
  renameTree: (id: string, name: string) => call<SpaceStatus>('rename_tree', { id, name }),
  // The whole folder goes to the Mac's Trash, or none of it does.
  trashTree: (id: string) => call<SpaceStatus>('trash_tree', { id }),
  restoreTrashedTree: () => call<SpaceStatus>('restore_trashed_tree'),
  // The folders of the space that are not in the library, what they hold and what can be done with them.
  folderOffers: () => call<FolderOffer[]>('folder_offers'),
  lookAtFolder: (folder: string) => call<PickedFolder>('look_at_folder', { folder }),
  bringFolder: (folder: string, how: ComeIn) => call<FolderOffer>('bring_folder', { folder, how }),
  addTree: (folder: string) => call<SpaceStatus>('add_tree', { folder }),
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
  // «Dónde estamos» as its view draws it, every day on the author's own clock. Nothing is written.
  whereWeAreView: (workId: string) => call<WhereWeAreView>('where_we_are_view', { workId }),
  closeWork: () => call<void>('close_work'),
  /** The relationships a root belongs to, from their own files: no map is built. */
  rootRelations: (workId: string, rootId: string) => call<RootRelation[]>('root_relations', { workId, rootId }),
  workMap: (workId: string, group: string | null, current: string | null) => call<MapView>('work_map', { workId, group, current }),
  // The nodes the author moved on the map (kept in `.vivarium/map-pins.json`), and «Reordenar», which clears them.
  mapPins: (workId: string) => call<MapPin[]>('map_pins', { workId }),
  pinMapNode: (workId: string, rootId: string, x: number, y: number) => call<MapPin[]>('pin_map_node', { workId, rootId, x, y }),
  // Notes the bring-in kept in the archive whose type the kit has now: brought in as roots, or the proposal declined.
  bringArchivedRoots: (workId: string, fingerprint: string) => call<ArchivedReceipt>('bring_archived_roots', { workId, fingerprint }),
  declineArchivedRoots: (workId: string, fingerprint: string) => call<void>('decline_archived_roots', { workId, fingerprint }),
  clearMapPins: (workId: string) => call<void>('clear_map_pins', { workId }),
  // What one line of the map is made of, and how many scenes its two ends share.
  mapEdge: (workId: string, first: string, second: string) => call<MapEdgeDetail>('map_edge', { workId, first, second }),
  // A labelled link is kept in the front matter of the root it starts from.
  addLink: (workId: string, from: string, to: string, label: string) => call<void>('add_link', { workId, from, to, label }),
  changeLink: (workId: string, link: { readonly owner: string; readonly to: string; readonly label: string }, change: { readonly to: string | null; readonly label: string | null }) =>
    call<void>('change_link', { workId, owner: link.owner, to: link.to, label: link.label, newTo: change.to, newLabel: change.label }),
  removeLink: (workId: string, link: { readonly owner: string; readonly to: string; readonly label: string }) =>
    call<void>('remove_link', { workId, owner: link.owner, to: link.to, label: link.label }),
  // The links of a root that lead to a missing file, pointed at another root: `apply` false only says what would be written.
  repairLink: (workId: string, link: { readonly owner: string; readonly broken: string; readonly newRoot: string }, apply: boolean) =>
    call<LinkRepairText[]>('repair_link', { workId, owner: link.owner, broken: link.broken, newRoot: link.newRoot, apply }),
  // The map stops drawing a link in a root's text; the text keeps it.
  hideTextLink: (workId: string, owner: string, to: string) => call<void>('hide_text_link', { workId, owner, to }),
  dismissSuggestion: (workId: string, owner: string, to: string) => call<void>('dismiss_suggestion', { workId, owner, to }),
  changeRelationEnd: (workId: string, relation: string, old: string, replacement: string) =>
    call<void>('change_relation_end', { workId, relation, old, new: replacement }),
  changeRelationLabel: (workId: string, relation: string, label: string) => call<void>('change_relation_label', { workId, relation, label }),
  // What the author says about a character in one scene: there, not there, or (null) the names decide.
  setScenePresence: (workId: string, at: { readonly branchId: string; readonly scene: number }, root: string, said: boolean | null) =>
    call<void>('set_scene_presence', { workId, branchId: at.branchId, scene: at.scene, root, said }),
  workTimeline: (workId: string, group: string | null, current: string | null) => call<Timeline>('work_timeline', { workId, group, current }),
  // Puts an event whose words do not place it before another event (or last), writing its order in its own file.
  arrangeEvent: (workId: string, eventId: string, base: string, before: string | null) => call<Timeline>('arrange_event', { workId, eventId, base, before }),
  // The work's canon: transcripts and sources, by who said what to whom and where.
  canonDocuments: (workId: string) => call<CanonDocument[]>('canon_documents', { workId }),
  canonDocument: (workId: string, document: string) => call<CanonDocumentView>('canon_document', { workId, document }),
  canonSearch: (workId: string, query: CanonSearchQuery) => call<CanonSearch>('canon_search', { workId, query }),
  rootCanon: (workId: string, rootId: string) => call<CanonSearch>('root_canon', { workId, rootId }),
  previewMaterial: (name: string, bytes: readonly number[]) => call<MaterialPreview>('preview_material', { name, bytes }),
  addMaterial: (workId: string, name: string, bytes: readonly number[]) => call<string>('add_material', { workId, name, bytes }),
  addMaterialPictures: (workId: string, title: string, files: readonly (readonly [string, readonly number[]])[]) =>
    call<string>('add_material_pictures', { workId, title, files }),
  addMaterialLink: (workId: string, link: string) => call<string>('add_material_link', { workId, link }),
  keepMaterialAgain: (workId: string, id: string) => call<boolean>('keep_material_again', { workId, id }),
  underlineMaterial: (workId: string, id: string, line: string, on: boolean) => call<void>('underline_material', { workId, id, line, on }),
  materialUsage: (workId: string, id: string) => call<MaterialUse[]>('material_usage', { workId, id }),
  removeMaterial: (workId: string, id: string) => call<void>('remove_material', { workId, id }),
  restoreMaterial: (workId: string, id: string) => call<void>('restore_material', { workId, id }),
  materialPage: (workId: string, id: string, page: number) => call<string>('material_page', { workId, id, page }),
  openMaterialPage: (workId: string, id: string) => call<void>('open_material_page', { workId, id }),
  confirmCanonLine: (workId: string, line: { readonly document: string; readonly line: string; readonly speaker: string | null; readonly addressee: string | null }) =>
    call<CanonDocumentView>('confirm_canon_line', { workId, ...line }),
  dismissCanonProposal: (workId: string, document: string, line: string) =>
    call<CanonDocumentView>('dismiss_canon_proposal', { workId, document, line }),
  attributeCanon: (workId: string, document: string) => call<ReviewStage>('attribute_canon', { workId, document }),
  // Canon documents are in versions like the rest of the work: listed, and put back over what the file holds.
  canonVersions: (workId: string, document: string) => call<VersionList>('canon_versions', { workId, document }),
  /** The exact text a version holds of a canon document: read before it is restored. */
  canonVersionText: (workId: string, document: string, versionId: string) =>
    call<string>('canon_version_text', { workId, document, versionId }),
  restoreCanonVersion: (workId: string, document: string, versionId: string) =>
    call<CanonDocumentView>('restore_canon_version', { workId, document, versionId }),
  listRoots: (workId: string) => call<RootCatalogue>('list_roots', { workId }),
  openRoot: (workId: string, rootId: string) => call<RootView>('open_root', { workId, rootId }),
  /** A root as it reads now, without opening it: what a view inside a text shows. */
  peekRoot: (workId: string, rootId: string) => call<RootView>('peek_root', { workId, rootId }),
  setRootFields: (workId: string, rootId: string, base: string, fields: RootFieldEdit[]) =>
    call<RootView>('set_root_fields', { workId, rootId, base, fields }),
  /** The bytes a file attached beside a document weighs, by the path the document links it with. */
  attachmentSize: (workId: string | null, owner: string, link: string) => call<number>('attachment_size', { workId, owner, link }),
  branchMentions: (workId: string, branchId: string, paragraphs: readonly MentionParagraph[]) =>
    call<MentionMark[]>('branch_mentions', { workId, branchId, paragraphs }),
  mentionPreview: (workId: string, rootId: string) => call<PreviewRoot>('mention_preview', { workId, rootId }),
  discoveries: (workId: string) => call<Discoveries>('discoveries', { workId }),
  changeDiscovery: (workId: string, rootId: string, change: DiscoveryChange) =>
    call<DiscoveryReceipt>('change_discovery', { workId, rootId, change }),
  setMetricsAside: (workId: string, change: AsideChange) => call<void>('set_metrics_aside', { workId, change }),
  workMetrics: (workId: string, draft: MetricsDraft | null): Promise<WorkMetrics> => call<WorkMetrics>('work_metrics', { workId, draft }),
  projectHealth: (workId: string): Promise<HealthFinding[]> => call<HealthFinding[]>('project_health', { workId }),
  liveHealth: (claude: ClaudeStatus, codex: CodexStatus, model: DictationModel): Promise<HealthFinding[]> =>
    call<HealthFinding[]>('live_health', { claude, codex, model }),
  rebuildIndex: (workId: string) => call<void>('rebuild_index', { workId }),
  resolveAlias: (workId: string, alias: string, keep: string) => call<void>('resolve_alias', { workId, alias, keep }),
  dropAlias: (workId: string, alias: string) => call<void>('drop_alias', { workId, alias }),
  keepAlias: (workId: string, alias: string) => call<void>('keep_alias', { workId, alias }),
  recoverFile: (workId: string, path: string) => call<void>('recover_file', { workId, path }),
  codexSetup: () => call<void>('codex_setup'),
  /** Asks the main window to open a root, from the Settings window. */
  showRootInMain: (workId: string, rootId: string) => call<void>('show_root_in_main', { workId, rootId }),
  /** Asks the main window to open a place of a work, from the Settings window. */
  showPlaceInMain: (workId: string, kind: PlaceKind, id: string) => call<void>('show_place_in_main', { workId, kind, id }),
  onOpenPlaceRequest: (handler: (request: { workId: string; kind: PlaceKind; id: string }) => void): Promise<() => void> =>
    listen<{ workId: string; kind: PlaceKind; id: string }>('open-place', (event) => handler(event.payload)),
  onOpenRootRequest: (handler: (request: { workId: string; rootId: string }) => void): Promise<() => void> =>
    listen<{ workId: string; rootId: string }>('open-root', (event) => handler(event.payload)),

  rootMentions: (workId: string, rootId: string, draft: MentionDraft | null = null) =>
    call<RootMentions>('root_mentions', { workId, rootId, draft }),
  relationScenes: (workId: string, rootId: string) => call<RelationScenes>('relation_scenes', { workId, rootId }),
  dismissMention: (workId: string, branchId: string, revision: string, mark: MentionMark) =>
    call<void>('dismiss_mention', { workId, branchId, revision, mark }),
  createRoot: (workId: string, typeId: string, name: string, groupId: string | null) => call<RootView>('create_root', { workId, typeId, name, groupId }),
  renameRoot: (workId: string, rootId: string, base: string, name: string) => call<RootView>('rename_root', { workId, rootId, base, name }),
  createRelation: (workId: string, first: string, second: string, label: string) =>
    call<NewRelation>('create_relation', { workId, first, second, label }),
  /** Deletes a root over the revision the author saw: the file goes, the version history keeps a copy. */
  deleteRoot: (workId: string, rootId: string, base: string) => call<void>('delete_root', { workId, rootId, base }),
  deprecateRoot: (workId: string, rootId: string, base: string, replacement: string | null) =>
    call<RootView>('deprecate_root', { workId, rootId, base, replacement }),
  setRootContext: (workId: string, rootId: string, base: string, context: RootContext) =>
    call<RootView>('set_root_context', { workId, rootId, base, context }),
  /** Changes the picture, the cover or the gallery of a root: the file is already copied in beside it. */
  editRootMedia: (workId: string, rootId: string, base: string, edit: RootMediaEdit) =>
    call<RootView>('edit_root_media', { workId, rootId, base, edit }),
  reactivateRoot: (workId: string, rootId: string, base: string) => call<RootView>('reactivate_root', { workId, rootId, base }),
  setRootType: (workId: string, rootId: string, base: string, typeId: string) =>
    call<RootView>('set_root_type', { workId, rootId, base, typeId }),
  addTemplateProperty: (workId: string, id: string, edit: TemplatePropertyEdit) => call<void>('add_template_property', { workId, id, edit }),
  createConnectionRoot: (workId: string, rootId: string, base: string, withRoot: string) =>
    call<NewRelation>('create_connection_root', { workId, rootId, base, with: withRoot }),
  rootProperties: (workId: string, rootId: string) => call<RootProperties>('root_properties', { workId, rootId }),
  changeRootProperty: (workId: string, rootId: string, base: string, change: PropertyChange) =>
    call<RootProperties>('change_root_property', { workId, rootId, base, change }),
  rootPage: (workId: string, rootId: string) => call<RootPageData>('root_page', { workId, rootId }),
  usedProperties: (workId: string) => call<UsedProperty[]>('used_properties', { workId }),
  describeRoot: (workId: string, rootId: string, base: string, words: string) =>
    call<string>('describe_root', { workId, rootId, base, words }),
  removeRootProperty: (workId: string, rootId: string, base: string, name: string) =>
    call<RemovedProperty>('remove_root_property', { workId, rootId, base, name }),
  undoRootRemoval: (workId: string, undo: string) => call<void>('undo_root_removal', { workId, undo }),
  templates: (workId: string) => call<TemplateView[]>('templates', { workId }),
  species: (workId: string) => call<SpeciesView>('species', { workId }),
  createTemplate: (workId: string, title: string, group: string, from: string | null) =>
    call<string>('create_template', { workId, title, group, from }),
  renameTemplate: (workId: string, id: string, title: string, group: string) => call<void>('rename_template', { workId, id, title, group }),
  arrangeTemplate: (workId: string, id: string, places: TemplatePlace[]) => call<void>('arrange_template', { workId, id, places }),
  changeTemplateProperty: (workId: string, id: string, name: string, edit: TemplatePropertyEdit) =>
    call<number>('change_template_property', { workId, id, name, edit }),
  removeTemplateProperty: (workId: string, id: string, name: string) => call<void>('remove_template_property', { workId, id, name }),
  previewTemplateHolds: (workId: string, id: string, name: string, holds: string) =>
    call<HoldsPreview>('preview_template_holds', { workId, id, name, holds }),
  changeTemplateHolds: (workId: string, id: string, name: string, holds: string) =>
    call<void>('change_template_holds', { workId, id, name, holds }),
  deleteTemplate: (workId: string, id: string) => call<number>('delete_template', { workId, id }),
  resetTemplate: (workId: string, id: string) => call<void>('reset_template', { workId, id }),
  copyTemplate: (workId: string, id: string, toWorkId: string) => call<void>('copy_template', { workId, id, toWorkId }),
  undoTemplateChange: (workId: string) => call<void>('undo_template_change', { workId }),
  previewRootTemplate: (workId: string, rootId: string, id: string) =>
    call<TemplateSwitch>('preview_root_template', { workId, rootId, id }),
  changeRootTemplate: (workId: string, rootId: string, id: string) => call<void>('change_root_template', { workId, rootId, id }),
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
  // With `noted`, the check is written to the decision log: the one the author asks for, not the ones that follow her typing.
  checkNorm: (workId: string, branchId: string, noted: boolean) => call<NormReport>('check_norm', { workId, branchId, noted }),
  // With `only`, some slips of the check as it gave them, the fix is those alone.
  fixNorm: (workId: string, branchId: string, base: string, fix: { placements: CommentPlacement[]; only: readonly NormSlip[] | null }) =>
    call<SaveReceipt>('fix_norm', { workId, branchId, base, placements: fix.placements, only: fix.only }),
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
  /** Deletes a branch that is not published, and what it holds: the version history keeps a copy. */
  deleteBranch: (workId: string, branchId: string) => call<TreeEdit>('delete_branch', { workId, branchId }),
  /** Gives a branch another type, or none: only its `x-vivarium-level` line changes. */
  setBranchType: (workId: string, branchId: string, typeId: string | null) =>
    call<TreeEdit>('set_branch_type', { workId, branchId, typeId }),
  /** The types the work's branches may have, the kit's and its own. */
  workTypes: (workId: string) => call<WorkTypes>('work_types', { workId }),
  setSpecies: (workId: string, edit: SpeciesEdit) => call<SpeciesView>('set_species', { workId, edit }),
  undoLevel: (workId: string) => call<SpeciesView>('undo_level', { workId }),
  addLevel: (workId: string, level: SpeciesLevel) => call<SpeciesView>('add_level', { workId, level }),
  removeLevel: (workId: string, levelId: string, noteTitle: string) => call<SpeciesView>('remove_level', { workId, levelId, noteTitle }),
  saveWorkType: (workId: string, info: TypeInfo) => call<WorkTypes>('save_work_type', { workId, info }),
  removeWorkType: (workId: string, typeId: string) => call<WorkTypes>('remove_work_type', { workId, typeId }),
  restoreBranch: (workId: string, branchId: string) => call<TreeEdit>('restore_branch', { workId, branchId }),
  /** The branches and roots the author deleted, which the version history can give back. */
  deletedFiles: (workId: string) => call<DeletedFile[]>('deleted_files', { workId }),
  /** Brings a deleted branch or root back to its old path, as a new file; refused when something is there now. */
  restoreDeleted: (workId: string, id: string) => call<TreeEdit>('restore_deleted', { workId, id }),
  /** Records the branch as it is saved as a version with the author's name. */
  saveNamedVersion: (workId: string, branchId: string, name: string) =>
    call<NamedOutcome>('save_named_version', { workId, branchId, name }),
  /** Keeps what the author typed and has not saved as a version, without writing the file. */
  keepUnsavedText: (workId: string, branchId: string, blocks: BlockEdit[]) =>
    call<boolean>('keep_unsaved_text', { workId, branchId, blocks }),
  /** The words another program changed in a text, since the notice told of it. */
  outsidePassages: (workId: string, id: string) => call<OutsidePassage[]>('outside_passages', { workId, id }),
  /** Puts back what a text said before another program changed it; a missing one comes back to its place. */
  takeBackOutside: (workId: string, id: string) => call<void>('take_back_outside', { workId, id }),
  /** She looked at what other programs changed: only a new change is told again. */
  outsideSeen: (workId: string) => call<void>('outside_seen', { workId }),
  /** The tree of a work as its folder is now. */
  treeOnDisk: (workId: string) => call<TreeEdit>('tree_on_disk', { workId }),
  /** Tells the macOS menu which of its actions the screen can do now. */
  setMenuState: (enabled: string[], words: Record<string, string>) => call<void>('set_menu_state', { enabled, words }),
  /** The items of the macOS menu with whether each is available now. */
  menuState: () => call<[string, boolean][]>('menu_state'),
  /** Calls `handler` with the action the author chose in the macOS menu. Returns how to stop. */
  onAppMenu: (handler: (action: string) => void): Promise<() => void> =>
    listen<string>('app-menu', (event) => handler(event.payload)),
  /** What the author practises now, read from the practice guide. */
  /** A document the author keeps in the space itself, outside any work: the practice guide or its log. */
  openSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('open_space_document', { document }),
  peekSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('peek_space_document', { document }),
  saveSpaceDocument: (document: SpaceDocument, text: string, base: string) =>
    call<SpaceDocumentView>('save_space_document', { document, text, base }),
  saveSpaceDocumentEdits: (document: SpaceDocument, edits: readonly BlockEdit[], base: string, keepMine: boolean) =>
    call<SaveReceipt>('save_space_document_edits', { document, edits, base, keepMine }),
  createSpaceDocument: (document: SpaceDocument) => call<SpaceDocumentView>('create_space_document', { document }),
  branchPreparation: (workId: string, branchId: string) =>
    call<Preparation | null>('branch_preparation', { workId, branchId }),
  addBranch: (workId: string, parentId: string | null, level: string | null) => call<AddedBranch>('add_branch', { workId, parentId, level }),
  stillTyping: () => call<void>('still_typing', {}),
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
  /** What the whole space holds that can be brought in, and what the author is asked before it is. */
  spacePlan: () => call<SpacePlan>('space_plan'),
  setSpaceName: (name: string) => call<void>('set_space_name', { name }),
  setWorkKit: (source: string, kit: string | null) => call<void>('set_work_kit', { source, kit }),
  setWorkTitle: (source: string, title: string) => call<void>('set_work_title', { source, title }),
  setWorkIncluded: (source: string, included: boolean | null) => call<void>('set_work_included', { source, included }),
  decideDuplicate: (first: string, second: string, decision: string | null) =>
    call<void>('decide_duplicate', { first, second, decision }),
  /** Applies the plan of the space: its name and the works made of texts. */
  bringInSpace: () => call<MigrationProblem | null>('bring_in_space'),
  /** Calls `handler` each time the conversion of a folder made progress, ended or was undone. */
  onMigrationChanged: (handler: (folder: string) => void): Promise<() => void> =>
    listen<string>('migration-changed', (event) => handler(event.payload)),
  /** The author's voice, shared across their works. */
  voice: () => call<VoiceView>('voice'),
  /** Turns "Polish my voice" on or off. */
  setVoicePolish: (polish: boolean) => call<boolean>('set_voice_polish', { polish }),
  /** Asks where to save the voice as a skill and writes it there; null when the author closes the panel. */
  exportVoiceSkill: () => call<VoiceSkillReceipt | null>('export_voice_skill'),
  /** Marks a passage of a branch as "this is it" for the ideal voice. */
  markVoice: (workId: string, branchId: string, quote: string) => call<void>('mark_voice', { workId, branchId, quote }),
  /** Makes one change to the voice of a kind of writing and reads the voice again. */
  changeVoice: (kind: string, action: VoiceAction) => call<VoiceView>('change_voice', { kind, action }),
  /** Puts back what the last change to the voice wrote. */
  undoVoice: () => call<VoiceView>('undo_voice'),
  voiceHistory: (kind: string, name: string) => call<VoiceVersion[]>('voice_history', { kind, name }),
  voiceSentences: (query: string) => call<VoiceSentence[]>('voice_sentences', { query }),
  declineVoice: (text: string) => call<void>('decline_voice', { text }),
  /** Starts an empty voice from a document the author chooses; false when they choose none. */
  bringVoice: (kind: string) => call<boolean>('bring_voice', { kind }),
  /** The appearance the space is shown in, or the one it is changed to. */
  appearance: (next: Appearance | null = null) => call<Appearance>('appearance', { next }),
  /** Calls `handler` each time the space's appearance is chosen, in this window or another. Returns how to stop. */
  onAppearanceChanged: (handler: (appearance: Appearance) => void): Promise<() => void> =>
    listen<Appearance>('appearance-changed', (event) => handler(event.payload)),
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
  /** Brings the main window to the front. */
  showMainWindow: () => call<void>('show_main_window'),
  /** The pixels of the screen this window is on to each of its points. */
  screenScale: () => getCurrentWindow().scaleFactor(),
  /** Calls `handler` when the window moves to a screen with another scale. Returns how to stop. */
  onScreenScale: (handler: (scale: number) => void): Promise<() => void> =>
    getCurrentWindow().onScaleChanged(({ payload }) => handler(payload.scaleFactor)),
  /** Keeps this window's zoom while the author holds the slider of the size in it, or lets it follow her size again. */
  holdWindowZoom: (held: boolean) => call<void>('hold_window_zoom', { held }),
  /** Calls `handler` with whether this window is in full screen now, and again after each change of its size. Returns how to stop. */
  onFullScreen: (handler: (full: boolean) => void): Promise<() => void> => {
    const window = getCurrentWindow();
    const tell = (): void => void window.isFullscreen().then(handler, () => undefined);
    tell();
    return window.onResized(tell);
  },
  // Who tells the branch, and the front matter's point of view: a character root, or none.
  branchPointOfView: (workId: string, branchId: string) => call<PointOfView>('branch_point_of_view', { workId, branchId }),
  setBranchPointOfView: (workId: string, branchId: string, root: string | null, base: string) =>
    call<PointOfViewReceipt>('set_branch_point_of_view', { workId, branchId, root, base }),
  // The branch's front matter gets the planned day, or loses its line: nothing else is written.
  setBranchPlanned: (workId: string, branchId: string, planned: string | null, base: string) =>
    call<PlannedReceipt>('set_branch_planned', { workId, branchId, planned, base }),
  /** What each character moves part by part, the arcs the story announced and the warnings from both. */
  storyFunctions: (workId: string) => call<StoryFunctions>('story_functions', { workId }),
  /** The setups the story planted and has not paid, and the payoffs nothing planted. */
  storySetups: (workId: string) => call<StorySetups>('story_setups', { workId }),
  /** Every place of the work that says `text`, with no AI; null when a newer search started. */
  searchWork: (workId: string, text: string) => call<SearchReport | null>('search_work', { workId, text }),
  /** Fifty results from `offset`: of one place or of all (`area` null), and of one of its groups. */
  searchPage: (workId: string, text: string, from: { area: SearchArea | null; group: string | null; offset: number }) =>
    call<SearchPage>('search_page', { workId, text, ...from }),
  /** What became of a result since the search: the same, changed, silent or gone. */
  searchRecheck: (workId: string, text: string, result: SearchResult) => call<SearchRecheck>('search_recheck', { workId, text, result }),
  /** The last five searches of this tree on this computer. */
  recentSearches: (workId: string) => call<string[]>('recent_searches', { workId }),
  /** Keeps a search the author made, not each letter of it. */
  rememberSearch: (workId: string, text: string) => call<string[]>('remember_search', { workId, text }),
  forgetSearches: (workId: string) => call<void>('forget_searches', { workId }),
  /** The scenes of every part of the work, and the kinds of scene its kit names. */
  workScenes: (workId: string) => call<SceneList>('work_scenes', { workId }),
  /** Gives scenes an id, starts a scene, joins two, or writes what the author says about one; the branch is read again after. */
  moveBlocks: (workId: string, move: { from: string; to: string; blockIds: string[]; base: string }) =>
    call<void>('move_blocks', { workId, ...move }),
  undoBlockMove: (workId: string, from: string, to: string) => call<void>('undo_block_move', { workId, from, to }),
  sceneAction: (workId: string, branchId: string, base: string, action: SceneAction) =>
    call<SceneReceipt>('scene_action', { workId, branchId, base, action }),
  /** What a check of who is present would read, before it starts. Nothing is asked of the AI. */
  presencePreview: (workId: string, scope: PresenceScope) => call<PresencePreview>('presence_preview', { workId, scope }),
  /** Asks the fast model who is present in the scenes of a relationship or a part, and waits for it. */
  checkPresence: (workId: string, scope: PresenceScope) => call<ReviewStage>('check_presence', { workId, scope }),
  /** Stops the check that is running. */
  stopPresence: () => call<void>('stop_presence'),
  /** What the AI proposed of who is present and the author has not decided. */
  presenceProposals: (workId: string, scope: PresenceScope | null) => call<PresenceProposal[]>('presence_proposals', { workId, scope }),
  /** The author accepts a proposal: the character is present in the scene from now on. */
  acceptPresence: (workId: string, choice: PresenceChoice) => call<void>('accept_presence', { workId, choice }),
  /** The author sets a proposal aside; it is not offered again for the same text. */
  dismissPresence: (workId: string, choice: PresenceChoice) => call<void>('dismiss_presence', { workId, choice }),
  /** What the part's scenes do not agree about in the story's time and in who knows what. */
  storyWarnings: (workId: string, branchId: string) => call<StoryWarning[]>('story_warnings', { workId, branchId }),
  /** The places and the characters a scene's prose names. */
  sceneSuggestions: (workId: string, branchId: string, scene: number) =>
    call<SceneSuggestions>('scene_suggestions', { workId, branchId, scene }),
  /** The text of one scene as an earlier version of the branch had it. */
  sceneVersionText: (workId: string, branchId: string, versionId: string, sceneId: string) =>
    call<VersionText>('scene_version_text', { workId, branchId, versionId, sceneId }),
  // The part's publication state, in its own front matter: draft, approved or scheduled for a day.
  setBranchState: (workId: string, branchId: string, change: PublicationChange, base: string) =>
    call<StateReceipt>('set_branch_state', { workId, branchId, change, base }),
  /** Unlocks approved or published text for this opening of the part; the engine records it first. */
  unlockBranch: (workId: string, branchId: string) => call<UnlockReceipt>('unlock_branch', { workId, branchId }),
  /** The approved, scheduled and published parts with their days, from their front matter. */
  workCalendar: (workId: string) => call<Calendar>('work_calendar', { workId }),
  /** The views of «Vistas» that have something to show, and what the work remembers of them on this Mac. */
  workViews: (workId: string) => call<WorkViews>('work_views', { workId }),
  /** Keeps whether «Vistas» stands open (`null` leaves it), and that the view that appeared was told. */
  rememberRoute: (workId: string, route: boolean) => call<void>('remember_route', { workId, route }),
  rememberViews: (workId: string, open: boolean | null, told: boolean) => call<void>('remember_views', { workId, open, told }),
  /** The publishable parts as Entregas shows them, in the order they are published. */
  deliveries: (workId: string) => call<Deliveries>('deliveries', { workId }),
  /** Days, approvals and publications from Entregas: all of them or none, with what takes them back. */
  changeDeliveries: (workId: string, moves: DeliveryMove[]) => call<Undoable>('change_deliveries', { workId, moves }),
  takeBack: (workId: string, token: string) => call<void>('take_back', { workId, token }),
  copyPart: (workId: string, branchId: string) => call<CopyReceipt>('copy_part', { workId, branchId }),
  editNotebookEntry: (workId: string, id: string, base: string, edit: NotebookEdit) =>
    call<MarkedEntry>('edit_notebook_entry', { workId, id, base, edit }),
  markDecision: (workId: string, id: string, base: string, mark: DecisionMark) =>
    call<MarkedEntry>('mark_decision', { workId, id, base, mark }),
  writeDownDecision: (workId: string, text: string) => call<MarkedEntry>('write_down_decision', { workId, text }),
  /** The folder the author chose for the work's outputs, when she chose one. */
  outputsFolder: (workId: string) => call<string | null>('outputs_folder', { workId }),
  /** Asks the author for the outputs folder with the system's panel; null when she closes it. */
  chooseOutputsFolder: (workId: string) => call<string | null>('choose_outputs_folder', { workId }),
  /** Writes the HTML and the PDF of the saved, open part to the outputs folder. */
  writeOutputs: (workId: string, branchId: string, revision: string) =>
    call<OutputsReceipt>('write_outputs', { workId, branchId, revision }),
  /** What publishing the whole work would take and leave. */
  bookSummary: (workId: string) => call<BookSummary>('book_summary', { workId }),
  bookChanges: (workId: string) => call<BookChange[]>('book_changes', { workId }),
  /** Writes the HTML and the PDF of the whole work to the outputs folder. */
  saveBook: (workId: string, choice: BookChoice) => call<BookReceipt>('save_book', { workId, choice }),
  /** Stops the saving under way, which then writes nothing. */
  cancelBook: () => call<void>('cancel_book'),
  /** What the words of a moment are understood to say, for a property that holds one; nothing for any other. */
  understandDate: (workId: string, key: string, text: string) => call<Understanding | null>('understand_date', { workId, key, text }),
  understandMoment: (workId: string, text: string) => call<Understanding | null>('understand_moment', { workId, text }),
  /** Records that the author published the work today. */
  markBookPublished: (workId: string) => call<void>('mark_book_published', { workId }),
  /** Opens the Settings window beside this one, or brings it to the front when it is open. */
  openSettings: () => call<void>('open_settings'),
  openWorkId: () => call<string | null>('open_work_id'),
  /** The model of each task and the models that are connected now. */
  models: (workId: string | null) => call<ModelSettings>('models', { workId }),
  /** How the text looks, or what it is changed to. */
  textSettings: (next: TextSettings | null = null) => call<TextSettings>('text_settings', { next }),
  /** Calls `handler` each time the text's look is chosen, in this window or another. Returns how to stop. */
  onTextChanged: (handler: (text: TextSettings) => void): Promise<() => void> =>
    listen<TextSettings>('text-changed', (event) => handler(event.payload)),
  /** The blocks the author inserted last, the newest first; with `used`, the one they have just inserted is put in front. */
  recentBlocks: (used: string | null = null) => call<string[]>('recent_blocks', { used }),
  /** The widths of the workspace's side columns, or what they are changed to. */
  layoutSettings: (next: LayoutSettings | null = null) => call<LayoutSettings>('layout_settings', { next }),
  /** The skills in the author space, each with the mode the author gave it. */
  skills: () => call<SkillInfo[]>('skills'),
  setSkillMode: (name: string, mode: SkillMode) => call<void>('set_skill_mode', { name, mode }),
  setSkillHidden: (name: string, hidden: boolean) => call<void>('set_skill_hidden', { name, hidden }),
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
  /** «Copia en la nube» (P25). */
  cloudStatus: () => call<CloudStatus>('cloud_status'),
  cloudDeviceName: () => call<string>('cloud_device_name'),
  connectCloud: (request: CloudConnect) => call<CloudOutcome>('connect_cloud', { request }),
  findCloudCopy: (request: CloudConnect) => call<CloudOutcome>('find_cloud_copy', { request }),
  bringCloudSpace: (request: CloudConnect) => call<CloudOutcome>('bring_cloud_space', { request }),
  stopBringing: () => call<void>('stop_bringing'),
  catchUpCloud: () => call<void>('catch_up_cloud'),
  disconnectCloud: () => call<CloudStatus>('disconnect_cloud'),
  answerCloudQuestion: (id: string, answer: CloudAnswer) => call<CloudStatus>('answer_cloud_question', { id, answer }),
  undoCloudAnswer: (id: string) => call<CloudStatus>('undo_cloud_answer', { id }),
  cloudChanges: () => call<CloudDay[]>('cloud_changes'),
  cloudChange: (id: string, path: string) => call<CloudChangeDetail>('cloud_change', { id, path }),
  cloudDeletedTrees: () => call<CloudDeletedTree[]>('cloud_deleted_trees'),
  recoverTree: (folder: string) => call<void>('recover_tree', { folder }),
  cloudWouldLose: (workId: string) => call<CloudFile[]>('cloud_would_lose', { workId }),
  moveSpaceOutOfIcloud: (destination: string) => call<void>('move_space_out_of_icloud', { destination }),
  onCloudChanged: (handler: () => void): Promise<() => void> => listen('cloud-changed', () => handler()),
  onCloudArrived: (handler: (device: string, paths: string[]) => void): Promise<() => void> =>
    listen<[string, string[]]>('cloud-arrived', (event) => handler(...event.payload)),
  /** The window of Ajustes asks the main one for the page of the copy. */
  githubSignIn: () => call<GithubSignIn>('github_sign_in'),
  startGithubSignIn: () => call<GithubSignIn>('start_github_sign_in'),
  cancelGithubSignIn: () => call<GithubSignIn>('cancel_github_sign_in'),
  openGithubPage: (page: GithubPage) => call<void>('open_github_page', { page }),
  createGithubCopy: (request: GithubCreate) => call<CloudOutcome>('create_github_copy', { request }),
  githubCopies: () => call<GithubCopies>('github_copies'),
  onGithubSignIn: (handler: (state: GithubSignIn) => void): Promise<() => void> =>
    listen<GithubSignIn>('github-sign-in', (event) => handler(event.payload)),
  openCloudPage: () => emit('open-cloud'),
  onOpenCloudPage: (handler: () => void): Promise<() => void> => listen('open-cloud', () => handler()),
  publishInfo: (workId: string, branchId: string) => call<PublishInfo>('publish_info', { workId, branchId }),
  publishBranch: (workId: string, branchId: string, target: { edits: readonly BlockEdit[] | null; base: string; review: CommentEditState | null }) =>
    call<PublishReceipt>('publish_branch', { workId, branchId, blocks: target.edits, base: target.base, review: target.review }),
  /** What is half filled in the window of Ajustes goes to the main one, which stays when that one closes. */
  settingsForms: (forms: readonly HandedForm[]) => emit('settings-forms', forms),
  onSettingsForms: (handler: (forms: readonly HandedForm[]) => void): Promise<() => void> =>
    listen<readonly HandedForm[]>('settings-forms', (event) => handler(event.payload)),
  /** The window of Ajustes has opened and asks for what was left half filled in it; the main one answers with it. */
  askSettingsForms: () => emit('settings-forms-wanted'),
  onSettingsFormsAsked: (handler: () => void): Promise<() => void> => listen('settings-forms-wanted', () => handler()),
  returnSettingsForms: (forms: readonly HandedForm[]) => emit('settings-forms-kept', forms),
  onSettingsFormsReturned: (handler: (forms: readonly HandedForm[]) => void): Promise<() => void> =>
    listen<readonly HandedForm[]>('settings-forms-kept', (event) => handler(event.payload)),
  /** Calls `handler` each time the window or the app is asked to close. Returns how to stop. */
  onCloseRequested: (handler: () => void): Promise<() => void> => listen('close-requested', () => handler()),
  /** Calls `handler` each time the engine sees the open branch change on disk. Returns how to stop. */
  onBranchChangedOutside: (handler: (change: OutsideChange) => void): Promise<() => void> =>
    listen<OutsideChange>('branch-changed-outside', (event) => handler(event.payload)),
  /** Calls `handler` when other programs changed texts of the open work, once she has stopped writing. Returns how to stop. */
  onOutsideFiles: (handler: (notice: OutsideNotice) => void): Promise<() => void> =>
    listen<OutsideNotice>('outside-files', (event) => handler(event.payload)),
  onMentionRulesChanged: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('mention-rules-changed', (event) => handler(event.payload)),
  onGraphChanged: (handler: (workId: string) => void): Promise<() => void> =>
    listen<string>('graph-changed', (event) => handler(event.payload)),
  onCommentCreated: (handler: (change: CommentCreated) => void): Promise<() => void> =>
    listen<CommentCreated>('comment-created', (event) => handler(event.payload)),
  // The Vista of the work's documents and of the practice guide (P19): what each view shows, and «Decidir» or
  // «Descartar» on one paragraph of the open document, over the revision the editor is based on.
  documentView: (workId: string, documentId: string) => call<DocumentViewData>('document_view', { workId, documentId }),
  guideView: () => call<DocumentViewData>('guide_view'),
  documentViewAction: (workId: string, documentId: string, base: string, action: DocumentViewAction) =>
    call<DocumentViewReceipt>('document_view_action', { workId, documentId, base, action }),
  // The Escaleta's views (P19): what the work calls its outline, the author's own name for it, and whether a move on the
  // Tablero breaks the story's chronology, asked before it is made.
  outlineNaming: (workId: string) => call<OutlineNaming | null>('outline_naming', { workId }),
  setOutlineName: (workId: string, name: string | null) => call<OutlineNaming>('set_outline_name', { workId, name }),
  outlineMoveCheck: (workId: string, branchId: string, action: BranchMove) =>
    call<OutlineMoveCheck>('outline_move_check', { workId, branchId, action }),
  outlineChange: (workId: string, change: OutlineChange) => call<OutlineReceipt>('outline_change', { workId, change }),
  outlineUndo: (workId: string, token: string) => call<void>('outline_undo', { workId, token }),
  /** The views whose explanation the author has seen, after adding `seen` or taking back `again`. */
  howTos: (seen: string | null = null, again: string | null = null) => call<string[]>('how_tos', { seen, again }),
  /** Ajustes renamed the work's outline: the main window names it so. */
  outlineRenamed: (workId: string, name: string) => emit('outline-renamed', { workId, name }),
  onOutlineRenamed: (handler: (renamed: { workId: string; name: string }) => void): Promise<() => void> =>
    listen<{ workId: string; name: string }>('outline-renamed', (event) => handler(event.payload)),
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
  /** «Dar por asentado» or ticking an item of the list before publishing, over the guide's bytes the view was read from. */
  guideViewAction: (base: string, action: GuideViewAction) => call<DocumentViewReceipt>('guide_view_action', { base, action }),
};
