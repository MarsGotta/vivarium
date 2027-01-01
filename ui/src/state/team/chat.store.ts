import { computed, effect, inject, Injectable, linkedSignal, resource, signal, untracked } from '@angular/core';
import type { BranchView, ChangeCard, ChatAction, Model, ChatProposal, ChatRequest, ChatScreen, ChatTurn, ChatUpdate, ChatWriting, CommentCard, CommentRange, Conversation, ConversationChange, ReviewSelection } from '../../engine/bindings';
import { es, fill } from '../../copy/es';
import { asksToGo } from '../../rules/shell/ask-to-go';
import { toolOf } from '../../rules/team/task-models';
import { tidyQuote } from '../../rules/writing/quote';
import { screenOf } from '../../rules/shell/screen';
import { rereads } from '../../rules/team/proposed-change';
import { EngineError } from '../../engine/error';
import type { PrepareTeamAnswer } from '../../engine/client/team';
import { Engine } from '../../engine/engine.service';
import { CommentsStore } from '../review/comments.store';
import { ChatPlacesStore } from './chat-places.store';
import { ConnectionsStore } from './connections.store';
import { EditorBridge } from '../writing/editor-bridge';
import { type HeldForm, heldForm } from '../library/held-forms';
import { ModelsStore } from './models.store';
import { NotebookStore } from '../notebook/notebook.store';
import { NotesStore } from '../notebook/notes.store';
import { ReadingStore } from '../review/reading.store';
import { RootStore } from '../roots/root.store';
import { WorkStore } from '../writing/work.store';
import { VersionsStore } from '../writing/versions.store';
import { EngineWritesStore } from '../writing/engine-writes.store';
import { WorkspaceStore } from '../shell/workspace.store';
import { SpaceStore } from '../library/space.store';
import { CentreStore } from '../shell/centre.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { ResumeStore } from '../writing/resume.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { type Notice, Notices } from '../base/notices.store';

interface Moved {
  model: Model;
  name: string;
}
interface Selection {
  branch: BranchView;
  serial: number;
  quote: string;
  ranges: CommentRange[];
}
export interface ChatProseCard {
  id: string;
  branch: string;
  paragraph: number | null;
  card: CommentCard;
}

/** Where the draft waits while the conversations of the work are still being read: it is not known yet which one it goes in. */
const OPENING = 'opening';

/** Whether the reply ended well and its question asked to be taken there. */
const askedToGo = (turn: Conversation['turns'][number]): boolean => turn.stage === 'done' && asksToGo(turn.question);

/** The number of a paragraph in a text that is not the open one; 0 when it is not there. */
function paragraphIn(view: BranchView | null | undefined, block: string | undefined): number {
  return (view?.blocks.filter(({ kind }) => kind === 'paragraph').findIndex(({ id }) => id === block) ?? -1) + 1;
}

/** Whether a card writes the tree or a part, so that what is open is read again. */
const writesTree = (card: ChangeCard): boolean => card.items.some(({ change }) => rereads(change).tree);

@Injectable({ providedIn: 'root' })
export class ChatStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly history = inject(VersionsStore);
  private readonly writes = inject(EngineWritesStore);
  private readonly centre = inject(CentreStore);
  private readonly workspace = inject(WorkspaceStore);
  private readonly session = inject(EditorSessionStore);
  private readonly resume = inject(ResumeStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly comments = inject(CommentsStore);
  readonly connection = inject(ConnectionsStore);
  private readonly readings = inject(ReadingStore);
  private readonly models = inject(ModelsStore);
  private readonly places = inject(ChatPlacesStore);
  private readonly bridge = inject(EditorBridge);
  private readonly notes = inject(NotesStore);
  private readonly notebook = inject(NotebookStore);
  /** The replies seen being written in this session: only one of these may move her screen. */
  private readonly replying = new Map<string, number>();
  private readonly served = this.openWork.servedWork;
  private readonly read = resource({
    params: () => this.served() ?? undefined,
    loader: ({ params }) => this.engine.conversations(params.id),
  });
  private readonly updates = linkedSignal<ReadonlyMap<string, Conversation>>(() => {
    this.served();
    return new Map();
  });
  private readonly listening = Promise.all([
    this.engine.onChatUpdated((update) => this.receive(update)),
    this.engine.onChatWriting((reply) => this.grow(reply)),
  ]).catch(() => null);
  private readonly selected = linkedSignal<string | null | undefined>(() => {
    this.served();
    return undefined;
  });
  /** The work on screen, which she can write about before its conversations have been read. */
  private readonly onScreen = computed(() => this.openWork.id() ?? '');
  /** Whose the draft is: the open conversation, a new one, or none yet. */
  private readonly drafting = computed(() => this.opening() ? OPENING : this.selectedId() ?? '');
  /** Which conversation of which work the box stands for: one element serves them all. */
  readonly box = computed(() => `${this.onScreen()}/${this.drafting()}`);
  /** What she is writing in the open conversation: it is there when she comes back to it, or to its work. */
  private readonly words = this.wordsOf(() => this.drafting());
  private readonly early = this.wordsOf(() => OPENING);
  /** The fragment each next question is about. */
  private readonly selections = linkedSignal<ReadonlyMap<string, Selection | null>>(() => {
    this.openWork.visits();
    return new Map();
  });
  /** The conversations she deleted in this session: they leave the list at once. */
  private readonly removed = linkedSignal<ReadonlySet<string>>(() => {
    this.served();
    return new Set();
  });
  readonly rows = computed(() => {
    const rows = new Map((this.read.hasValue() ? this.read.value() : []).map((row) => [row.id, row]));
    for (const [id, row] of this.updates()) rows.set(id, row);
    const gone = this.removed();
    return [...rows.values()].filter((row) => !gone.has(row.id))
      .sort((left, right) => Date.parse(right.updatedAt) - Date.parse(left.updatedAt) || left.id.localeCompare(right.id));
  });
  /** The list as it is read: the ones she keeps on top, then the rest, newest first. */
  readonly listed = computed(() => [...this.rows()].sort((left, right) => Number(right.pinned ?? false) - Number(left.pinned ?? false)));
  readonly selectedId = computed(() => this.selected() === undefined ? this.rows()[0]?.id ?? null : this.selected() ?? null);
  readonly current = computed(() => this.rows().find((row) => row.id === this.selectedId()) ?? null);
  readonly turn = computed(() => this.current()?.turns.at(-1) ?? null);
  /** The branches of the work on screen, as they are called now: moving one in the tree changes it. */
  private readonly branches = computed(() => this.openWork.work()?.nodes.map(({ id }) => id).join('\n'));
  private readonly sent = linkedSignal<ReadonlyMap<string, Selection>>(() => {
    this.served();
    return new Map();
  });
  private readonly otherBranches = computed(() => [...new Set(
    (this.current()?.turns ?? []).flatMap(({ branch, branchProposals }) => (
      branch && branchProposals.length && branch.id !== this.session.loaded()?.view.id ? [branch.id] : [])),
  )], { equal: (left, right) => left.length === right.length && left.every((id, i) => id === right[i]) });
  private readonly otherProse = resource({
    params: () => {
      const work = this.served();
      const branches = this.otherBranches();
      return work && branches.length ? { work, branches } : undefined;
    },
    loader: async ({ params }) => new Map(await Promise.all(params.branches.map(async (branch) => [
      branch, await this.engine.peekBranch(params.work.id, branch).catch(() => null),
    ] as const))),
  });
  /** Whether the memory panel is open in place of the conversation. She may open it before the conversations have been read. */
  readonly memoryOpen = linkedSignal<boolean>(() => {
    this.openWork.visits();
    return false;
  });
  readonly running = computed(() => this.rows().some((row) => row.turns.at(-1)?.stage === 'thinking'));
  readonly busy = signal(false);
  readonly blocked = computed(() => this.busy() || this.running() || this.readings.busy() || this.session.editorBusy());
  readonly draft = computed(() => ({ text: this.words(), selection: this.selections().get(this.drafting()) ?? null }));
  /** The conversation and the part she took the tag off in: the next question there is about the whole work. */
  private readonly apart = signal<{ conversation: string; part: string | undefined } | null>(null);
  private readonly aboutWork = computed(() => {
    const apart = this.apart();
    return apart !== null && apart.conversation === this.drafting() && apart.part === this.session.current()?.id;
  });
  /** What the next question is about: the part that is open, or none when she took its tag off. */
  readonly branch = computed(() => this.draft().selection?.branch ?? (this.aboutWork() ? null : this.session.current()));
  /** The fragment a comment is being written on, while the text is as it was when it was chosen. */
  private readonly noteRanges = computed(() => {
    const note = this.comments.draft();
    return note && this.session.loaded() === note.loaded && this.session.editSerial() === note.stamp ? note.ranges : null;
  });
  readonly quotedRanges = computed(() => {
    const note = this.noteRanges();
    if (note) return note;
    const capture = this.draft().selection ?? this.sent().get(this.selectedId() ?? '');
    if (this.comments.tab() !== 'chat' || !capture || this.session.loaded()?.view !== capture.branch
      || this.session.editSerial() !== capture.serial) return [];
    return capture.ranges;
  });
  /** The model the author moved this conversation to, until the question that carries it is sent. */
  private readonly moved = linkedSignal<string | null, Moved | null>({ source: () => this.selectedId(), computation: () => null });
  /** The model that answers this conversation: the one it was moved to, else the chat task's. */
  readonly model = computed<Model>(() => this.moved()?.model ?? this.current()?.model ?? this.models.modelOf('chat') ?? 'claude');
  /** Which of its models answers: the one chosen for the conversation, else the one the chat task names; the tool's own word for its own choice. */
  readonly modelName = computed(() => {
    const tool = this.model();
    const named = [this.moved()?.name, this.current()?.modelName, this.models.chatName()];
    return named.find((name): name is string => !!name && toolOf(name) === tool) ?? tool;
  });
  /** Whether the AI that answers this conversation is connected. */
  private readonly modelConnected = computed(() => this.model() === 'codex' ? this.models.codexConnected() : this.connection.connected());
  readonly codexOffered = computed(() => this.models.codexConnected() && this.model() !== 'codex');
  readonly loadFailed = computed(() => this.read.error() !== undefined);
  readonly loading = computed(() => !this.served() || this.read.isLoading());
  /** The conversations of the work are being read for the first time: there is nothing to show yet. */
  readonly opening = computed(() => !this.served() || this.read.status() === 'loading');
  /** The chat takes the whole window. */
  readonly whole = computed(() => this.centre.view() === 'chat');
  /** There is a chat to show: an AI, or the look for one still under way, or what was said with it. */
  readonly available = computed(() => !this.noAi() || Boolean(this.rows().length));
  readonly issue = signal<'change' | 'send' | 'decision' | 'changed' | 'undo' | 'delete' | 'deleteRunning' | 'restore' | 'recorded' | null>(null);
  private readonly notices = inject(Notices);
  /** The notice of the last acceptance, with the conversation it was in. */
  private applied: { readonly notice: Notice; readonly conversationId: string | null } | null = null;
  private readonly space = inject(SpaceStore);
  /** A copy of a space has the same conversations: what was accepted in one is not taken back from the other. */
  private readonly taken = linkedSignal<string, ReadonlySet<string>>({ source: () => this.space.folder(), computation: () => new Set() });
  /** The proposals accepted in this session that can still be taken back. */
  readonly undoable = this.taken.asReadonly();
  /** Whether the author writes with no AI connected and no question under way: a state like any other, not a fault. */
  readonly noAi = computed(() => !this.modelConnected() && !this.running() && this.connection.state() !== 'checking');
  readonly disconnected = computed(() => this.turn()?.stage === 'disconnected'
    ? !this.reconnected()
    : this.noAi());
  private readonly reconnected = linkedSignal({
    source: () => this.turn()?.id,
    computation: () => false,
  });

  constructor() {
    // «Aún está respondiendo» holds only while the reply goes on.
    effect(() => {
      if (!this.running() && untracked(this.issue) === 'deleteRunning') this.issue.set(null);
    });
    effect(() => {
      if (!this.opening()) untracked(() => this.keepEarly());
    });
    effect(() => {
      this.branches();
      untracked(() => void this.readAgain());
    });
  }

  /**
   * A conversation is read with its cards where their part is now, so what was read before a move of the tree is read
   * again. A reply under way is left as it is here: it arrives already followed.
   */
  private async readAgain(): Promise<void> {
    const work = this.served();
    if (!work || !this.rows().length) return;
    const found = await this.engine.conversations(work.id).catch(() => []);
    if (this.served()?.id !== work.id) return;
    for (const row of found) if (!this.ahead(row)) this.remember(row);
  }

  /** Whether the window holds more of a conversation than was just read of it, or either has a reply under way. */
  private ahead(read: Conversation): boolean {
    const held = this.rows().find((row) => row.id === read.id);
    if (!held) return false;
    const thinking = [held, read].some((row) => row.turns.at(-1)?.stage === 'thinking');
    return thinking || Date.parse(held.updatedAt) > Date.parse(read.updatedAt);
  }

  private wordsOf(conversation: () => string): HeldForm<string> {
    return heldForm<string>(() => `chat/${this.onScreen()}/${conversation()}`, () => {
      const [work, open] = [this.onScreen(), this.selectedId()];
      return { name: es.unsaved.where.chat, show: () => work && this.showPanel(work).then(() => this.selected.set(open)) };
    }, '');
  }

  /** What she wrote, quoted or took off before the conversations were read goes on in the one that opened. */
  private keepEarly(): void {
    const [text, typed, quoted] = [this.early(), this.early.typed(), this.selections().get(OPENING)];
    this.early.drop();
    if (text && typed && !this.words.typed()) this.words.set(text);
    else if (text) this.suggest(text);
    this.selections.update((all) => new Map([...all].filter(([conversation]) => conversation !== OPENING)));
    if (quoted) this.quote(quoted);
    this.apart.update((apart) => apart?.conversation === OPENING ? { ...apart, conversation: this.drafting() } : apart);
  }

  private receive({ workId, conversation }: ChatUpdate): void {
    if (this.served()?.id !== workId) return;
    // A reply under way carries the name it began with: what she changed since is on disk, and stays.
    const known = conversation.turns.at(-1)?.stage === 'thinking' ? this.rows().find((row) => row.id === conversation.id) : undefined;
    this.remember(known ? { ...conversation, title: known.title, pinned: known.pinned } : conversation);
    this.follow(conversation);
  }

  /** A reply under way brings its own turn alone: the rest of its conversation is as it is here. */
  private grow({ workId, conversationId, turn }: ChatWriting): void {
    const known = this.rows().find((row) => row.id === conversationId);
    if (known?.turns.at(-1)?.id !== turn.id) return;
    this.receive({ workId, conversation: { ...known, turns: [...known.turns.slice(0, -1), turn] } });
  }

  /**
   * Takes her where the reply that has just ended says, when her question asked for it and she is still in that
   * conversation. A conversation read from disk never comes through here, so an old one moves nothing.
   */
  private follow(conversation: Conversation): void {
    const turn = conversation.turns.at(-1);
    if (!turn) return;
    if (turn.stage === 'thinking') {
      if (!this.replying.has(turn.id)) this.replying.set(turn.id, this.session.editSerial());
      return;
    }
    const written = this.replying.get(turn.id);
    this.replying.delete(turn.id);
    // What she has written meanwhile says she is at work where she is: the place stays offered below the answer.
    if (written !== this.session.editSerial() || !turn.opens || !askedToGo(turn)) return;
    // A new conversation has no id until the engine answers with it: she is still in it.
    const here = this.selectedId() === conversation.id || (this.busy() && this.selected() === null);
    if (here) this.places.open(turn.id, turn.opens, true);
  }

  private remember(conversation: Conversation): void {
    this.updates.update((rows) => new Map(rows).set(conversation.id, conversation));
  }

  choose(id: string | null): void {
    if (this.busy()) return;
    this.issue.set(null);
    this.closeSelected(id);
    this.selected.set(id);
    if (id === null) this.dropQuote();
  }

  /** Leaving a conversation closes it: the engine ends the AI process it kept for it. */
  private closeSelected(next: string | null): void {
    const work = this.served();
    const leaving = this.selectedId();
    if (work && leaving && leaving !== next) void this.engine.closeChat(work.id, leaving).catch(() => undefined);
  }

  setText(text: string): void {
    this.words.set(text);
  }

  /** Starts the next question for her. What she had already written stays, with the words after it. */
  suggest(text: string): void {
    if (this.words.typed()) this.words.set(`${this.words().trimEnd()}\n${text}`);
    else this.words.begin(text);
  }

  private quote(selection: Selection | null): void {
    this.selections.update((all) => new Map(all).set(this.drafting(), selection));
  }

  ask(quote: string, ranges: CommentRange[]): void {
    if (!this.about(quote, ranges)) return;
    this.history.backToNow();
    this.resume.end();
    this.comments.showTab('chat');
    this.composing.update((times) => times + 1);
  }

  /** The next question is about this fragment of the open text, wherever she writes it. */
  about(quote: string, ranges: CommentRange[]): boolean {
    const branch = this.session.loaded()?.view;
    if (!branch) return false;
    this.quote({ branch, serial: this.session.editSerial(), quote: tidyQuote(quote), ranges });
    return true;
  }

  /** Takes the quoted fragment off the draft: the next question goes without it. */
  dropQuote(): void {
    this.quote(null);
  }

  /** «×» on the tag of the part: the next question is about the whole work, until she opens another part or another conversation. */
  dropPart(): void {
    this.apart.set({ conversation: this.drafting(), part: this.session.current()?.id });
  }

  /** Counts each time she asks to write to the AI, for the composer to take the keys. */
  readonly composing = signal(0);

  /** Counts each time the conversation comes back to the panel, for its composer to take the keys where she had them. */
  readonly resumed = signal(0);

  /** Opens the chat for her to write in. Nothing is sent. */
  compose(): void {
    this.comments.showTab('chat');
    this.workspace.showPanel(true);
    if (this.roots.active()) this.workspace.showRootPanel(true);
    this.composing.update((times) => times + 1);
  }

  /** Opens the chat with the root named in the composer. Nothing is sent. */
  askAboutRoot(name: string): void {
    this.suggest(fill(es.roots.aboutRoot, { name }));
    this.comments.showTab('chat');
    this.workspace.showRootPanel(true);
  }

  /** Takes her back to a form she left half filled in this panel, in its work: the chat, or the memory of the team over it. */
  async showPanel(work: string, memory: (() => void) | null = null): Promise<void> {
    await this.work.openRequested(work, { form: async () => {
      this.comments.showTab('chat');
      this.workspace.showPanel(true);
      this.workspace.showRootPanel(true);
      this.memoryOpen.set(memory !== null);
      memory?.();
    } });
  }

  async send(): Promise<void> {
    const branch = this.branch();
    const { text, selection } = this.draft();
    if (!text.trim() || this.disconnected()) return;
    const apart = branch === null;
    await this.submit(async () => {
      if (!await this.session.flushPending()) throw new Error('Pending editor save');
      return {
        kind: 'send', conversationId: this.selectedId(), branchId: branch?.id ?? null,
        text, selection: branch && this.captured(branch, selection),
        ...this.carried(), panel: this.openPanel(), screen: this.screen(selection !== null), prepare: null,
      };
    });
    // The conversation has its id now, and she took the part off it.
    if (apart && this.issue() === null) this.dropPart();
  }

  /** The fragment the question quotes, as the open text has it: a text that changed since asks for it again. */
  private captured(branch: BranchView, selection: Selection | null): ReviewSelection | null {
    const loaded = this.session.loaded();
    const same = loaded?.view.id === branch.id
      && (!selection || (loaded.view === selection.branch && this.session.editSerial() === selection.serial));
    if (!same) throw new Error('Selection changed');
    return selection ? { revision: loaded.revision, ranges: selection.ranges } : null;
  }

  /** The conversation that prepares the team, once it has started: the row in Memoria reads how its turn ended. */
  readonly preparing = signal<string | null>(null);

  /** Starts the conversation that prepares the team: it reads her notes and proposes who the team is and how she works. */
  async prepareTeam(): Promise<boolean> {
    const branch = this.session.current();
    if (!branch || this.disconnected() || this.blocked()) return false;
    this.preparing.set(null);
    await this.submit(async () => {
      if (!await this.session.flushPending()) throw new Error('Pending editor save');
      return {
        kind: 'send', conversationId: null, branchId: branch.id, text: es.team.question,
        selection: null, ...this.carried(), panel: 'memoria', prepare: true,
      };
    });
    if (this.issue() !== null) return false;
    this.preparing.set(this.selectedId());
    return true;
  }

  /**
   * Prepares the team when Settings asks, which has no work of its own: in the open part's chat, or an answer that says a work (and a
   * part of it) must be open first.
   */
  async prepareTeamForSettings(): Promise<PrepareTeamAnswer> {
    if (!this.openWork.work() || !this.session.current()) return 'noWork';
    return (await this.prepareTeam()) ? 'started' : 'blocked';
  }

  async retry(): Promise<void> {
    const conversationId = this.selectedId();
    if (conversationId && !this.disconnected()) await this.submit(() => ({ kind: 'retry', conversationId, ...this.carried(), panel: this.openPanel(), screen: this.screen(false) }));
  }

  /** Moves the conversation to Codex and answers its last question again there. */
  async continueWithCodex(): Promise<void> {
    const conversationId = this.selectedId();
    if (conversationId && this.models.codexConnected()) await this.submit(() => ({ kind: 'retry', conversationId, model: 'codex', panel: this.openPanel(), screen: this.screen(false) }));
  }

  /** The panel the author has open, in the app's own word for it: the engine tells the team where she is. */
  private openPanel(): string {
    const roots = this.roots;
    if (roots.notebookOpen()) return 'cuaderno';
    return roots.active() ? 'raiz' : this.comments.tab();
  }

  /** What she has on the screen, worked out only when she sends, so it never slows her typing. */
  private screen(quoted: boolean): ChatScreen | undefined {
    const place = this.bridge.place?.();
    return place ? screenOf(place, this.bridge.editor?.selection.onScreen() ?? null, quoted) : undefined;
  }

  /** Answers this conversation with another model from the next question on. */
  moveTo(model: Model, name: string): void {
    this.moved.set(null);
    if (model !== this.model() || name !== this.modelName()) this.moved.set({ model, name });
  }

  /** What a request says of the model: nothing unless she moved the conversation. */
  private carried(): { model: Model | null; modelName?: string } {
    const moved = this.moved();
    return moved ? { model: moved.model, modelName: moved.name } : { model: null };
  }

  private async submit(request: () => ChatRequest | Promise<ChatRequest>): Promise<void> {
    const work = this.served();
    if (!work || this.blocked()) return;
    this.issue.set(null);
    this.busy.set(true);
    try {
      await this.listening;
      const input = await request();
      // The first reply event can arrive before IPC returns. Keep the draft selected until it is sent.
      if (input.kind === 'send') this.selected.set(input.conversationId);
      const id = await this.engine.startChat(work.id, input);
      if (this.served() !== work) return;
      if (input.kind === 'send') {
        const selection = this.draft().selection;
        this.sent.update((sent) => {
          const captures = new Map(sent);
          if (selection) captures.set(id, selection);
          else captures.delete(id);
          return captures;
        });
        this.words.drop();
        this.quote(null);
      }
      this.selected.set(id);
      // A quick result can arrive before IPC returns. Keep that event and refresh the disk snapshot.
      this.read.reload();
    } catch {
      if (this.served() === work) this.issue.set('send');
    } finally {
      this.busy.set(false);
    }
  }

  async stop(id = this.selectedId()): Promise<void> {
    const work = this.served();
    if (!work || !id) return;
    try {
      await this.engine.stopChat(work.id, id);
    } catch {
      this.issue.set('send');
    }
  }

  async reconnect(): Promise<void> {
    await this.connection.authenticate(true);
    this.reconnected.set(this.connection.connected());
  }

  reload(): void {
    this.read.reload();
  }

  /** Decides a proposal of a conversation that may not be the one in the panel, as a root's card does. */
  async decideFor(workId: string, conversationId: string, proposalId: string, action: ChatAction): Promise<void> {
    await this.engine.decideChat(workId, conversationId, proposalId, action);
  }

  async decide(proposal: ChatProposal, action: ChatAction): Promise<boolean> {
    const work = this.served();
    const id = this.selectedId();
    if (!work || !id || this.blocked()) return false;
    this.issue.set(null);
    this.busy.set(true);
    try {
      const saved = await this.writes.applyChatDecision(action.kind === 'accept' ? proposal.target : null, async () => {
        this.remember(await this.engine.decideChat(work.id, id, proposal.id, action));
      });
      const recorded = saved && this.decisionRecorded(proposal.id);
      if (!recorded) this.issue.set('decision');
      else if (action.kind === 'accept') this.announce(proposal);
      return recorded;
    } catch (error) {
      await this.handleDocumentError(error, work.id, id, proposal);
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  /** «Aceptar» or «Rechazar» on a card of changes: the roots it writes are read again. */
  async decideCard(card: ChangeCard, action: ChatAction): Promise<boolean> {
    const work = this.served();
    const id = this.selectedId();
    if (!work || !id || this.blocked() || !(await this.savedBeside())) return false;
    this.issue.set(null);
    this.busy.set(true);
    try {
      const decide = async (): Promise<void> => {
        this.remember(await this.engine.decideChat(work.id, id, card.id, action));
      };
      // A rejection writes nothing of the work.
      const saved = await (action.kind === 'apply' && writesTree(card)
        ? this.writes.writeBeside(decide)
        : this.writes.applyChatDecision(null, decide));
      await this.afterCard(id, card);
      return saved;
    } catch (error) {
      await this.cardRefused(work.id, id, error);
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  private async afterCard(conversationId: string, card: ChangeCard): Promise<void> {
    const kept = this.cardNow(conversationId, card.id) ?? card;
    const taken = kept.items.filter((item) => item.status === 'accepted');
    if (taken.length && taken.every((item) => item.undoable)) this.taken.update((ids) => new Set(ids).add(card.id));
    await this.readAfter(kept);
  }

  /** The card she saw is not the one kept: it is read again and said. */
  private async cardRefused(workId: string, conversationId: string, error: unknown): Promise<void> {
    const changed = error instanceof EngineError && error.code === 'externalEditConflict';
    if (changed) await this.refreshConversation(workId, conversationId);
    this.issue.set(changed ? 'changed' : 'decision');
  }

  /** «Deshacer» on a card of changes. */
  async undoCard(card: ChangeCard): Promise<void> {
    if (!(await this.savedBeside())) return;
    if (await this.undo(card.id, this.selectedId(), writesTree(card))) await this.readAfter(card);
  }

  /** What she typed beside the text, on a root's page or a note's, is saved before a card writes. */
  private async savedBeside(): Promise<boolean> {
    const note = this.notes.current();
    return (await this.roots.flush()) && (!note || this.notes.flush(note.work, note.key));
  }

  private cardNow(conversationId: string, cardId: string): ChangeCard | undefined {
    const turns = this.rows().find((row) => row.id === conversationId)?.turns ?? [];
    return turns.flatMap((turn) => turn.changes ?? []).find((card) => card.id === cardId);
  }

  private async readAfter(card: ChangeCard): Promise<void> {
    if (card.items.some(({ change }) => rereads(change).notebook)) this.notebook.reload();
    const ids = card.items.flatMap(({ change }) => 'root' in change ? [change.root] : []);
    await this.roots.followFolder(ids, new Map());
  }

  /** Gives a conversation another name, or keeps it on top of the list. What was said in it stays as it was. */
  async change(id: string, change: ConversationChange): Promise<boolean> {
    const work = this.served();
    if (!work) return false;
    this.issue.set(null);
    try {
      const changed = await this.engine.changeConversation(work.id, id, change);
      const known = this.rows().find((row) => row.id === id);
      if (this.served() === work) this.remember({ ...(known ?? changed), title: changed.title, pinned: changed.pinned });
      return true;
    } catch {
      this.issue.set('change');
      return false;
    }
  }

  /**
   * «Eliminar conversación»: it leaves the list at once and, if it was open, the new conversation shows. The engine
   * ends its process and keeps it in the versions; «Deshacer» brings it back for a few seconds. A conversation that
   * is still answering is not deleted.
   */
  async deleteConversation(id: string): Promise<void> {
    const work = this.served();
    const row = this.rows().find((one) => one.id === id);
    if (!work || !row || this.busy()) return;
    if (row.turns.at(-1)?.stage === 'thinking') {
      this.issue.set('deleteRunning');
      return;
    }
    this.issue.set(null);
    const open = this.leave(id);
    try {
      await this.engine.deleteConversation(work.id, id);
      // Its cards that waited went with it, also those an open root showed.
      this.roots.proposals.reload();
      const back = (): void => void this.restoreDeleted({ id, open });
      this.notices.say({ text: es.chat.deleted, icon: 'check', action: { label: es.chat.undo, run: back } });
    } catch {
      this.removed.update((ids) => new Set([...ids].filter((one) => one !== id)));
      if (open) this.selected.set(id);
      this.issue.set('delete');
    }
  }

  /**
   * The conversation leaves the list and, when it was open, the new conversation shows. An acceptance of it cannot be
   * taken back once it is gone, so its offer goes with it. Whether it was the open one.
   */
  private leave(id: string): boolean {
    const open = this.selectedId() === id;
    this.removed.update((ids) => new Set(ids).add(id));
    if (open) this.selected.set(null);
    if (this.applied?.conversationId === id) this.notices.drop(this.applied.notice);
    return open;
  }

  /** «Deshacer» on the notice: the conversation deleted last comes back, as it was. */
  private async restoreDeleted(gone: { readonly id: string; readonly open: boolean }): Promise<void> {
    const work = this.served();
    if (!work) return;
    try {
      await this.engine.restoreConversation(work.id, gone.id);
      this.removed.update((ids) => new Set([...ids].filter((one) => one !== gone.id)));
      // It comes back as it was: open again, when it was the open one, and its waiting cards with it.
      if (gone.open && this.selected() === null) this.selected.set(gone.id);
      this.read.reload();
      this.roots.proposals.reload();
    } catch {
      this.issue.set('restore');
      // Pressed in the passing notice: the chat may not be in sight.
      this.notices.say({ text: es.chat.restoreError });
    }
  }

  private announce(proposal: ChatProposal): void {
    // A decision makes an entry of its own: it is taken back from the notebook, not from here.
    if (proposal.kind === 'decision') return;
    this.taken.update((ids) => new Set(ids).add(proposal.id));
    this.offerUndo(proposal, this.selectedId());
  }

  private offerUndo(proposal: ChatProposal, conversationId: string | null): void {
    const action = { label: es.chat.undo, run: () => void this.undoOffered(proposal, conversationId) };
    const notice = this.notices.say({ text: fill(es.chat.applied, { name: proposal.label }), icon: 'check', action });
    this.applied = { notice, conversationId };
  }

  /**
   * «Deshacer» of the passing notice, pressed from wherever she is: it stays on offer while nothing can be taken back, and a
   * refusal is said there too, as the chat may not be in sight.
   */
  private async undoOffered(proposal: ChatProposal, conversationId: string | null): Promise<void> {
    if (this.blocked()) return this.offerUndo(proposal, conversationId);
    if (!await this.undo(proposal.id, conversationId) && this.issue() === 'undo') this.notices.say({ text: es.chat.undoChanged });
  }

  private targetOf(conversationId: string, proposalId: string): string | null {
    const turns = this.rows().find((row) => row.id === conversationId)?.turns ?? [];
    return turns.flatMap((turn) => turn.proposals).find((card) => card.id === proposalId)?.target ?? null;
  }

  /** «Deshacer»: puts the file back as it was before the acceptance, if it still holds what the acceptance wrote. */
  async undo(id: string, conversationId = this.selectedId(), tree = false): Promise<boolean> {
    const work = this.served();
    if (!work || !conversationId || this.blocked()) return false;
    const target = this.targetOf(conversationId, id);
    this.issue.set(null);
    this.notices.drop(this.applied?.notice ?? null);
    this.busy.set(true);
    try {
      const back = async (): Promise<void> => {
        await this.engine.undoProposal(work.id, { kind: 'chat', conversationId }, id);
      };
      const saved = await (tree ? this.writes.writeBeside(back) : this.writes.applyChatDecision(target, back));
      await this.refreshConversation(work.id, conversationId);
      return saved;
    } catch {
      this.issue.set('undo');
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  /** The versions of the work, where what changed since can be read: beside the text, so the chat of the whole window gives way to it. */
  openVersions(): void {
    if (this.whole()) this.centre.backToText();
    this.comments.showVersions();
    this.workspace.showPanel(true);
  }

  private async handleDocumentError(error: unknown, workId: string, id: string, proposal: ChatProposal): Promise<void> {
    const changed = error instanceof EngineError && error.code === 'externalEditConflict';
    if (changed) await this.refreshConversation(workId, id);
    // The engine refuses a plot decision the notebook already holds: that is said as it is.
    const recorded = proposal.kind === 'decision' && error instanceof EngineError && error.code === 'invalid';
    this.issue.set(changed ? 'changed' : recorded ? 'recorded' : 'decision');
  }

  private decisionRecorded(id: string): boolean {
    return this.current()?.turns.some((turn) => turn.proposals.some(
      (card) => card.id === id && card.status !== 'open',
    )) ?? false;
  }

  private async refreshConversation(workId: string, id: string): Promise<void> {
    const rows = await this.engine.conversations(workId).catch(() => []);
    const current = rows.find((row) => row.id === id);
    if (current && this.served()?.id === workId) this.remember(current);
  }

  proseCards(turn: ChatTurn): ChatProseCard[] {
    const branch = turn.branch?.id;
    if (branch === undefined) return [];
    const loaded = this.session.loaded()?.view;
    const active = branch === loaded?.id;
    const view = active ? loaded : this.otherProse.value()?.get(branch);
    const cards = active ? this.comments.cards() : view?.comments;
    return turn.branchProposals.flatMap((id) => {
      const card = cards?.find(({ comment }) => comment.id === id);
      if (!card || card.comment.proposal === null) return [];
      const block = card.ranges[0]?.blockId;
      const paragraph = active && block ? this.session.paragraphNumber(block) : paragraphIn(view, block);
      return [{ id, branch, card, paragraph: paragraph || null }];
    });
  }

  async decideProse(card: ChatProseCard, replacement: string | null): Promise<boolean> {
    const { quote, proposal } = card.card.comment;
    if (proposal === null || this.blocked()) return false;
    this.issue.set(null);
    this.busy.set(true);
    try {
      const result = await this.writeProseDecision(card, quote, proposal, replacement);
      if (result !== 'done') this.issue.set(result === 'stale' ? 'changed' : 'decision');
      return result === 'done';
    } catch {
      this.issue.set('decision');
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  private async writeProseDecision(card: ChatProseCard, quote: string, proposal: string, replacement: string | null) {
    const open = this.session.loaded()?.view.id;
    const result = await this.decideIn(card, quote, proposal, replacement);
    // From the whole window she goes back to the part she had open, not to the one this changed.
    if (this.whole() && open !== undefined && open !== card.branch) await this.work.openBranch(open);
    return result;
  }

  private async decideIn({ branch, id }: ChatProseCard, quote: string, proposal: string, replacement: string | null) {
    if (this.session.loaded()?.view.id !== branch) await this.work.openBranch(branch);
    if (this.session.loaded()?.view.id !== branch) return 'failed';
    const ranges = this.comments.cards()?.find(({ comment }) => comment.id === id)?.ranges ?? [];
    return this.comments.review(replacement === null
      ? { kind: 'reject', id, proposal, reason: null }
      : { kind: 'accept', id, ranges, quote, proposal, replacement });
  }
}
