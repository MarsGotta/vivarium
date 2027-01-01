import { Injectable, Injector, computed, inject, resource, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { AgentContext, AgentDocument, AgentDocumentView, AgentLayer, MemoryView } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { ChatStore } from './chat.store';
import { type HeldPlace, heldForm } from '../library/held-forms';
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
  private readonly injector = inject(Injector);
  /** Her document as she is writing it, for the work it was opened in: it stays while the panel shows something else, or another work. */
  private readonly editing = heldForm<{ view: AgentDocumentView; text: string } | null>(() => `memory/${this.target().work ?? ''}`, (): HeldPlace => {
    const { work } = this.target();
    const name = es.memory.editHeading[this.editing()?.view.document ?? 'work'];
    return { name: fill(es.unsaved.where.team, { name }), show: () => work && this.injector.get(ChatStore).showPanel(work, () => this.over.set({ kind: 'list' })) };
  }, null);
  /** What stands in the panel over the list, or over the document she is writing. */
  private readonly over = signal<PanelView>({ kind: 'list' });
  readonly view = computed<PanelView>(() => {
    const [over, editing] = [this.over(), this.editing()];
    return over.kind === 'list' && editing ? { kind: 'edit', ...editing } : over;
  });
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

  /** Back to what is under the piece she is reading. From a document she was writing, that lets her changes go. */
  back(): void {
    this.issue.set(null);
    if (this.over().kind === 'list') this.editing.drop();
    this.over.set({ kind: 'list' });
  }

  /** «Por revisar», over whatever the panel showed. */
  showTray(): void {
    this.over.set({ kind: 'tray' });
  }

  async edit(document: AgentDocument): Promise<void> {
    this.issue.set(null);
    try {
      const { work } = this.target();
      const view = await this.engine.agentDocument(work, document);
      if (work !== this.target().work) return;
      this.over.set({ kind: 'list' });
      this.editing.begin({ view, text: view.text });
    } catch {
      this.issue.set('save');
    }
  }

  type(text: string): void {
    const now = this.editing();
    if (now) this.editing.set({ ...now, text });
  }

  /** Keeps the text; an empty one takes her file away, and the text that ships with the app speaks again. */
  async save(text: string | null = null): Promise<boolean> {
    const now = this.editing();
    if (!now || this.busy()) return false;
    this.busy.set(true);
    this.issue.set(null);
    try {
      await this.engine.saveAgentDocument(this.target().work, now.view.document, text ?? now.text, now.view.hash);
      this.editing.drop();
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
      this.over.set({ kind: 'memory', view: await this.engine.agentMemory(this.target().work, layer, slug), asking: false });
    } catch {
      this.issue.set('delete');
    }
  }

  ask(asking: boolean): void {
    this.over.update((now) => (now.kind === 'memory' ? { ...now, asking } : now));
  }

  async remove(): Promise<void> {
    const now = this.view();
    if (now.kind !== 'memory' || this.busy()) return;
    this.busy.set(true);
    this.issue.set(null);
    try {
      await this.engine.deleteAgentMemory(this.target().work, now.view.layer, now.view.slug);
      this.over.set({ kind: 'list' });
      this.refresh();
    } catch {
      this.issue.set('delete');
    } finally {
      this.busy.set(false);
    }
  }
}
