import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { AgentContext, AgentDocument, AgentDocumentView, AgentLayer, MemoryView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { TrayStore } from './tray.store';

/** What the author is doing in the panel: reading the list, writing one of her documents or reading one memory. */
export type PanelView =
  | { kind: 'list' }
  | { kind: 'edit'; view: AgentDocumentView; text: string }
  | { kind: 'memory'; view: MemoryView; asking: boolean }
  | { kind: 'tray' };

/** The memory panel: the pieces the team receives, the author's own writes in them and her memories. */
@Injectable({ providedIn: 'root' })
export class MemoryStore {
  private readonly engine = inject(Engine);
  private readonly tray = inject(TrayStore);
  private readonly target = signal<{ work: string | null; turn: string | null; request: number }>({ work: null, turn: null, request: 0 });
  private readonly read = resource({
    params: () => this.target(),
    loader: ({ params }) => this.engine.agentContext(params.work),
  });
  readonly context = computed<AgentContext | null>(() => (this.read.hasValue() ? this.read.value() : null));
  readonly loading = computed(() => this.read.isLoading() && !this.read.hasValue());
  readonly unavailable = computed(() => this.read.error() !== undefined);
  readonly view = signal<PanelView>({ kind: 'list' });
  /** What went wrong with the author's last write, so the panel says it calmly. */
  readonly issue = signal<'save' | 'changed' | 'delete' | null>(null);
  readonly busy = signal(false);

  /** Shows the layers of this work (or of the space alone), and reads them again when a turn has gone. */
  use(work: string | null, turn: string | null): void {
    this.target.update((now) => (now.work === work && now.turn === turn ? now : { work, turn, request: now.request + 1 }));
    this.tray.use(work);
  }

  refresh(): void {
    this.target.update((now) => ({ ...now, request: now.request + 1 }));
  }

  back(): void {
    this.issue.set(null);
    this.view.set({ kind: 'list' });
  }

  async edit(document: AgentDocument): Promise<void> {
    this.issue.set(null);
    try {
      const view = await this.engine.agentDocument(this.target().work, document);
      this.view.set({ kind: 'edit', view, text: view.text });
    } catch {
      this.issue.set('save');
    }
  }

  type(text: string): void {
    this.view.update((now) => (now.kind === 'edit' ? { ...now, text } : now));
  }

  /** Keeps the text; an empty one takes her file away, and the text that ships with the app speaks again. */
  async save(text: string | null = null): Promise<boolean> {
    const now = this.view();
    if (now.kind !== 'edit' || this.busy()) return false;
    this.busy.set(true);
    this.issue.set(null);
    try {
      await this.engine.saveAgentDocument(this.target().work, now.view.document, text ?? now.text, now.view.hash);
      this.view.set({ kind: 'list' });
      this.refresh();
      return true;
    } catch (error) {
      this.issue.set(error instanceof EngineError && error.code === 'externalEditConflict' ? 'changed' : 'save');
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  async open(layer: AgentLayer, slug: string): Promise<void> {
    this.issue.set(null);
    try {
      this.view.set({ kind: 'memory', view: await this.engine.agentMemory(this.target().work, layer, slug), asking: false });
    } catch {
      this.issue.set('delete');
    }
  }

  ask(asking: boolean): void {
    this.view.update((now) => (now.kind === 'memory' ? { ...now, asking } : now));
  }

  async remove(): Promise<void> {
    const now = this.view();
    if (now.kind !== 'memory' || this.busy()) return;
    this.busy.set(true);
    this.issue.set(null);
    try {
      await this.engine.deleteAgentMemory(this.target().work, now.view.layer, now.view.slug);
      this.view.set({ kind: 'list' });
      this.refresh();
    } catch {
      this.issue.set('delete');
    } finally {
      this.busy.set(false);
    }
  }
}
