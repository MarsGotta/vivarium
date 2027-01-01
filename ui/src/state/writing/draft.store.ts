import { DestroyRef, Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { ChatStage, DraftAction, DraftCursor, DraftState, DraftUpdate, Model, Run } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { ChatStore } from '../team/chat.store';
import { CommentsStore } from '../review/comments.store';
import { es } from '../../copy/es';
import { listenTo } from '../../rules/listen-to';
import { EditorBridge } from './editor-bridge';
import { heldForm } from '../library/held-forms';
import { ModelsStore } from '../team/models.store';
import { SecondReadingStore } from '../review/second-reading.store';
import { WorkStore } from './work.store';
import { VersionsStore } from './versions.store';
import { EngineWritesStore } from './engine-writes.store';
import { EditorSessionStore, type Loaded } from './editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { type Notice, type NoticeAction, Notices } from '../base/notices.store';

interface Target {
  work: string;
  loaded: Loaded;
}

interface Request {
  target: Target;
  cursor: DraftCursor | null;
}

interface DraftEdit {
  target: Target;
  id: string;
  paragraphs: Run[][];
}

const EDIT_PAUSE_MS = 250;

@Injectable()
export class DraftStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly history = inject(VersionsStore);
  private readonly writes = inject(EngineWritesStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly chat = inject(ChatStore);
  private readonly models = inject(ModelsStore);
  private readonly secondReading = inject(SecondReadingStore);
  private readonly comments = inject(CommentsStore);
  private readonly target = computed<Target | null>(() => {
    const work = this.openWork.servedWork()?.id;
    const loaded = this.session.loaded();
    return work && loaded ? { work, loaded } : null;
  });
  private readonly snapshot = signal<{ target: Target; value: DraftState } | null>(null);
  private readonly generation = signal<{ work: string; branch: string } | null>(null);
  private request = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private edit: DraftEdit | null = null;
  private writing: Promise<boolean> | null = null;

  readonly requestDialog = signal<Request | null>(null);
  /** What she asks of the draft, for the part it is for: kept until it is asked for or cancelled. */
  readonly direction = heldForm(() => `draft/${this.target()?.work ?? ''}/${this.target()?.loaded.view.id ?? ''}`, () => {
    const [work, branch] = [this.target()?.work, this.target()?.loaded.view.id];
    const show = () => work && branch && this.work.openRequested(work, { form: async () => {
      await this.work.openBranch(branch);
      await this.openRequest();
    } });
    return { name: es.unsaved.where.draft, show };
  }, '');
  private readonly notices = inject(Notices);
  /** The notice of the last thing said of a draft. */
  private told: Notice | null = null;
  /** Claude stopped the draft at its usage limit: the editor says so and how to carry on. */
  readonly limit = signal(false);
  readonly changing = signal(false);
  readonly through = computed(() => {
    const current = this.target();
    const saved = this.snapshot();
    return current === saved?.target ? saved.value : null;
  });
  readonly versions = computed(() => this.through()?.versions ?? []);
  readonly active = computed(() => this.versions().find((item) => item.id === this.through()?.active));
  readonly activeIndex = computed(() => this.versions().findIndex((item) => item.id === this.active()?.id));
  readonly busy = computed(() => this.generation() !== null);
  /** The branch a draft is being written for, while one is. */
  readonly generating = computed(() => this.generation()?.branch ?? null);
  /** The model of the run being written, or of the last one asked for. */
  private readonly runModel = signal<Model | null>(null);
  private lastRun: { action: DraftAction; target: Target } | null = null;
  /** The model that writes drafts now: the one this run was asked for, else the draft task's. */
  readonly model = computed<Model>(() => this.runModel() ?? this.models.modelOf('draft') ?? 'claude');
  /** Whether Codex can write the draft that was just stopped at Claude's limit, this time. */
  readonly codexOffered = computed(() => this.models.codexConnected() && this.model() !== 'codex');
  readonly canGenerate = computed(() => !this.busy() && !this.changing()
    && !this.chat.blocked() && this.drafterConnected() && !this.session.reading());
  private readonly drafterConnected = computed(() => (this.models.modelOf('draft') === 'codex'
    ? this.models.codexConnected() : this.chat.connection.connected()) || this.models.codexConnected());
  readonly canRequest = computed(() => Boolean(this.through() && !this.active() && this.canGenerate()));

  constructor() {
    const destroy = inject(DestroyRef);
    this.bridge.settleDraft = () => this.flush();
    destroy.onDestroy(() => {
      clearTimeout(this.timer);
      this.bridge.settleDraft = null;
    });
    void listenTo(destroy, this.engine.onDraftUpdated, (event) => this.receive(event));
    effect(() => {
      const current = this.target();
      untracked(() => this.follow(current));
    });
  }

  private follow(target: Target | null): void {
    this.requestDialog.set(null);
    this.notices.drop(this.told);
    this.limit.set(false);
    if (target) void this.refresh(target);
  }

  private async refresh(target: Target): Promise<void> {
    const request = ++this.request;
    try {
      const value = await this.engine.draftState(target.work, target.loaded.view.id);
      if (request === this.request && target === this.target()) this.show(target, value);
    } catch {
      if (request === this.request && target === this.target()) this.say('error');
    }
  }

  private show(target: Target, value: DraftState): void {
    this.snapshot.set({ target, value });
    if (value.stage === 'thinking') this.generation.set({ work: target.work, branch: target.loaded.view.id });
    if (value.stale) this.say('stale');
  }

  private receive({ workId, branchId, stage }: DraftUpdate): void {
    // One draft is written at a time, so one that ends is the one waited for, wherever its part has moved to meanwhile.
    if (this.generation()?.work === workId) this.generation.set(null);
    const target = this.target();
    if (target?.work !== workId || target.loaded.view.id !== branchId) return;
    this.showStage(stage);
    void this.refresh(target);
  }

  private showStage(stage: ChatStage): void {
    if (stage === 'usageLimit') this.limit.set(true);
    else if (stage !== 'done' && stage !== 'stopped') this.say('error');
  }

  async openRequest(): Promise<void> {
    const target = this.target();
    if (!target || !this.canRequest()) return;
    const cursor = this.bridge.editor?.slots.draftCursor() ?? null;
    try {
      const direction = await this.engine.draftDirection(target.work, target.loaded.view.id);
      if (target !== this.target()) return;
      if (!this.direction.typed()) this.direction.begin(direction);
      this.requestDialog.set({ target, cursor });
    } catch {
      if (target === this.target()) this.say('error');
    }
  }

  cancelRequest(): void {
    this.direction.drop();
    this.requestDialog.set(null);
  }

  async requestDraft(): Promise<void> {
    const request = this.requestDialog();
    const direction = this.direction();
    this.requestDialog.set(null);
    if (!request || request.target !== this.target()) return;
    if (await this.session.flushPending() && request.target === this.target()) {
      const started = await this.generate({ kind: 'request', cursor: request.cursor, direction, model: null }, request.target);
      if (started && request.target === this.target()) this.direction.drop();
    }
  }

  async again(id: string): Promise<void> {
    const target = this.target();
    if (target && await this.session.flushPending() && target === this.target()) {
      await this.generate({ kind: 'again', id, model: null }, target);
    }
  }

  private async generate(action: DraftAction, target: Target): Promise<boolean> {
    if (this.busy() || this.changing()) return false;
    this.notices.drop(this.told);
    this.limit.set(false);
    this.comments.showTab('versiones');
    const run = { work: target.work, branch: target.loaded.view.id };
    this.generation.set(run);
    this.runModel.set('model' in action ? action.model ?? null : null);
    this.lastRun = { action, target };
    const started = await this.change(target, action);
    if (!started && this.generation() === run) this.generation.set(null);
    return started;
  }

  /** Writes the draft that stopped at Claude's limit with Codex, this time only. */
  async useCodex(): Promise<void> {
    const last = this.lastRun;
    if (!last || last.target !== this.target() || !this.codexOffered()) return;
    if (last.action.kind !== 'request' && last.action.kind !== 'again') return;
    await this.generate({ ...last.action, model: 'codex' }, last.target);
  }

  async stop(): Promise<void> {
    const run = this.generation();
    if (!run) return;
    try {
      await this.engine.draftAction(run.work, run.branch, { kind: 'stop' });
      if (this.generation() === run) this.generation.set(null);
    } catch {
      this.say('error');
    }
  }

  async restore(id: string): Promise<void> {
    const target = this.target();
    if (target && await this.flush()) {
      this.history.backToNow();
      this.notices.drop(this.told);
      await this.change(target, { kind: 'restore', id });
    }
  }

  async discard(id: string): Promise<void> {
    const target = this.target();
    if (target && await this.flush() && await this.change(target, { kind: 'discard', id })) {
      this.say('discarded', { label: es.drafts.undo, run: () => void this.restore(id) });
    }
  }

  async accept(id: string): Promise<void> {
    const target = this.target();
    if (!target || this.changing()) return;
    this.changing.set(true);
    try {
      const accepted = await this.writes.applyChatDecision(target.loaded.view.id, async () => {
        const value = await this.engine.draftAction(target.work, target.loaded.view.id, { kind: 'accept', id });
        this.show(target, value);
      });
      if (accepted) void this.secondReading.afterDraft();
      else this.say('refused');
    } catch {
      this.say('stale');
    } finally {
      this.changing.set(false);
    }
  }

  private async change(target: Target, action: DraftAction): Promise<boolean> {
    if (target !== this.target() || this.changing()) return false;
    this.changing.set(true);
    const request = ++this.request;
    try {
      const result = await this.engine.draftAction(target.work, target.loaded.view.id, action);
      if (target === this.target() && request === this.request) {
        this.show(target, result);
      }
      return true;
    } catch {
      if (target === this.target()) this.say('error');
      return false;
    } finally {
      this.changing.set(false);
    }
  }

  edited(id: string, paragraphs: Run[][]): void {
    const target = this.target();
    if (!target || this.active()?.id !== id) return;
    this.edit = { target, id, paragraphs };
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.flush(), EDIT_PAUSE_MS);
  }

  flush(): Promise<boolean> {
    clearTimeout(this.timer);
    this.writing ??= this.drainEdits().finally(() => { this.writing = null; });
    return this.writing;
  }

  private async drainEdits(): Promise<boolean> {
    while (this.edit) {
      const edit = this.edit;
      this.edit = null;
      if (!await this.saveEdit(edit)) {
        this.edit ??= edit;
        return false;
      }
    }
    return true;
  }

  private async saveEdit({ target, id, paragraphs }: DraftEdit): Promise<boolean> {
    try {
      const value = await this.engine.draftAction(target.work, target.loaded.view.id, { kind: 'edit', id, paragraphs });
      if (target === this.target() && this.active()?.id === id && !this.busy()) this.show(target, value);
      return true;
    } catch {
      this.say('error');
      return false;
    }
  }

  private say(words: 'discarded' | 'stale' | 'refused' | 'error', action: NoticeAction | null = null): void {
    this.told = this.notices.say({ text: es.drafts[words], action });
  }
}
