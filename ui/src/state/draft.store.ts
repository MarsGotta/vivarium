import { DestroyRef, Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { ChatStage, DraftAction, DraftCursor, DraftState, DraftUpdate, Run } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { ChatStore } from './chat.store';
import { CommentsStore } from './comments.store';
import { EditorBridge } from './editor-bridge';
import { type Loaded, WorkStore } from './work.store';

interface Target {
  work: string;
  loaded: Loaded;
}

interface Request {
  target: Target;
  cursor: DraftCursor | null;
  direction: string;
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
  private readonly bridge = inject(EditorBridge);
  private readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  private readonly target = computed<Target | null>(() => {
    const work = this.work.servedWork()?.id;
    const loaded = this.work.loaded();
    return work && loaded ? { work, loaded } : null;
  });
  private readonly snapshot = signal<{ target: Target; value: DraftState } | null>(null);
  private readonly generation = signal<{ work: string; branch: string } | null>(null);
  private request = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private edit: DraftEdit | null = null;
  private writing: Promise<boolean> | null = null;

  readonly requestDialog = signal<Request | null>(null);
  readonly notice = signal<'discarded' | 'stale' | 'error' | null>(null);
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
  readonly canGenerate = computed(() => !this.busy() && !this.changing()
    && !this.chat.blocked() && this.chat.connection.connected() && !this.work.reading());
  readonly canRequest = computed(() => Boolean(this.through() && !this.active() && this.canGenerate()));
  readonly undoDiscard = signal<string | null>(null);

  constructor() {
    const destroy = inject(DestroyRef);
    this.bridge.settleDraft = () => this.flush();
    destroy.onDestroy(() => {
      clearTimeout(this.timer);
      this.bridge.settleDraft = null;
    });
    this.engine.onDraftUpdated((event) => this.receive(event))
      .then((stop) => destroy.destroyed ? stop() : destroy.onDestroy(stop))
      .catch(() => undefined);
    effect(() => {
      const current = this.target();
      untracked(() => this.follow(current));
    });
  }

  private follow(target: Target | null): void {
    this.requestDialog.set(null);
    this.notice.set(null);
    this.limit.set(false);
    this.undoDiscard.set(null);
    if (target) void this.refresh(target);
  }

  private async refresh(target: Target): Promise<void> {
    const request = ++this.request;
    try {
      const value = await this.engine.draftState(target.work, target.loaded.view.id);
      if (request === this.request && target === this.target()) this.show(target, value);
    } catch {
      if (request === this.request && target === this.target()) this.notice.set('error');
    }
  }

  private show(target: Target, value: DraftState): void {
    this.snapshot.set({ target, value });
    if (value.stage === 'thinking') this.generation.set({ work: target.work, branch: target.loaded.view.id });
    if (value.stale) this.notice.set('stale');
  }

  private receive({ workId, branchId, stage }: DraftUpdate): void {
    const generation = this.generation();
    if (generation?.work === workId && generation.branch === branchId) this.generation.set(null);
    const target = this.target();
    if (target?.work !== workId || target.loaded.view.id !== branchId) return;
    this.showStage(stage);
    void this.refresh(target);
  }

  private showStage(stage: ChatStage): void {
    if (stage === 'usageLimit') this.limit.set(true);
    else if (stage !== 'done' && stage !== 'stopped') this.notice.set('error');
  }

  async openRequest(): Promise<void> {
    const target = this.target();
    if (!target || !this.canRequest()) return;
    const cursor = this.bridge.editor?.draftCursor() ?? null;
    try {
      const direction = await this.engine.draftDirection(target.work, target.loaded.view.id);
      if (target === this.target()) this.requestDialog.set({ target, cursor, direction });
    } catch {
      if (target === this.target()) this.notice.set('error');
    }
  }

  async requestDraft(direction: string): Promise<void> {
    const request = this.requestDialog();
    this.requestDialog.set(null);
    if (!request || request.target !== this.target()) return;
    if (await this.work.flushPending() && request.target === this.target()) {
      await this.generate({ kind: 'request', cursor: request.cursor, direction }, request.target);
    }
  }

  async again(id: string): Promise<void> {
    const target = this.target();
    if (target && await this.work.flushPending() && target === this.target()) {
      await this.generate({ kind: 'again', id }, target);
    }
  }

  private async generate(action: DraftAction, target: Target): Promise<void> {
    if (this.busy() || this.changing()) return;
    this.notice.set(null);
    this.limit.set(false);
    this.comments.tab.set('versiones');
    const run = { work: target.work, branch: target.loaded.view.id };
    this.generation.set(run);
    const started = await this.change(target, action);
    if (!started && this.generation() === run) this.generation.set(null);
  }

  async stop(): Promise<void> {
    const run = this.generation();
    if (!run) return;
    try {
      await this.engine.draftAction(run.work, run.branch, { kind: 'stop' });
      if (this.generation() === run) this.generation.set(null);
    } catch {
      this.notice.set('error');
    }
  }

  async restore(id: string): Promise<void> {
    const target = this.target();
    if (target && await this.flush()) {
      this.work.backToNow();
      this.notice.set(null);
      this.undoDiscard.set(null);
      await this.change(target, { kind: 'restore', id });
    }
  }

  async discard(id: string): Promise<void> {
    const target = this.target();
    if (target && await this.flush() && await this.change(target, { kind: 'discard', id })) {
      this.undoDiscard.set(id);
      this.notice.set('discarded');
    }
  }

  async accept(id: string): Promise<void> {
    const target = this.target();
    if (!target || this.changing()) return;
    this.changing.set(true);
    try {
      await this.work.applyChatDecision(target.loaded.view.id, async () => {
        const value = await this.engine.draftAction(target.work, target.loaded.view.id, { kind: 'accept', id });
        this.show(target, value);
      });
    } catch {
      this.notice.set('stale');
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
      if (target === this.target()) this.notice.set('error');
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
      this.notice.set('error');
      return false;
    }
  }
}
