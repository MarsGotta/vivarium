import { Injectable, inject, signal } from '@angular/core';
import type { AdditionOutcome, AdditionRequest, AdditionSource, NewRootRequest } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EditorBridge } from '../writing/editor-bridge';
import { RootStore } from './root.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** Where the card stands: the box of the selection it was opened for. */
export interface AddAnchor {
  readonly top: number;
  readonly left: number;
  readonly bottom: number;
}

/** What the words are and where they were taken from. */
export interface AddRequest {
  readonly words: string;
  /** A whole block of the open part, kept as it stands. */
  readonly block?: string | null;
  readonly image?: boolean;
  readonly anchor: AddAnchor;
  /** A chat's, the canon's or a note's; the open part when not said. */
  readonly from?: 'chat' | 'canon' | 'note';
  readonly path?: string | null;
  readonly title?: string | null;
}

export interface OpenAddition {
  readonly source: AdditionSource;
  readonly anchor: AddAnchor;
  readonly image: boolean;
  /** The name of a new root, when she already asked to make one. */
  readonly create: string | null;
}

function keptKey(rootId: string, words: string): string {
  return `${rootId}\n${words.replace(/\s+/gu, ' ').trim()}`;
}

/** The one door to «Añadir a una raíz»: the selection, a block's menu, the chat, the canon and «/» come through here. */
@Injectable({ providedIn: 'root' })
export class AddToRoot {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly bridge = inject(EditorBridge);
  readonly request = signal<OpenAddition | null>(null);

  private readonly fresh = signal<ReadonlySet<string>>(new Set());

  /** Notes words kept in a root now: its page says «añadido ahora» until the app closes. */
  remember(rootId: string, words: string): void {
    this.fresh.update((now) => new Set([...now, keptKey(rootId, words)]));
  }

  isNew(rootId: string, words: string): boolean {
    return this.fresh().has(keptKey(rootId, words));
  }

  /** Opens the card beside the selection. The text is saved first, so that what is kept is what the file says. */
  async open(request: AddRequest, create: string | null = null): Promise<void> {
    if (!this.openWork.work() || create === null && !request.words.trim() && !request.block) return;
    await this.session.flushPending();
    this.request.set({
      source: this.source(request),
      anchor: request.anchor,
      image: request.image ?? false,
      create,
    });
  }

  /** «Crear una raíz» with a name already given, from the caret. */
  create({ name }: { name: string }): Promise<void> {
    const at = this.bridge.editor?.selection.point() ?? { top: window.innerHeight / 3, left: window.innerWidth / 3 };
    return this.open({ words: name, anchor: { ...at, bottom: at.top + 24 } }, name);
  }

  close(): void {
    this.request.set(null);
  }

  /** Keeps the words in a root that is there. */
  keep(workId: string, request: AdditionRequest): Promise<AdditionOutcome> {
    return this.engine.addToRoot(workId, request);
  }

  /** Makes a new root from the words. */
  makeRoot(workId: string, request: NewRootRequest): Promise<AdditionOutcome> {
    return this.engine.createAdditionRoot(workId, request);
  }

  /** «Deshacer»: what was added goes, with the root made for it. */
  takeBack(workId: string, id: string): Promise<void> {
    return this.engine.undoAddition(workId, id);
  }

  private source(request: AddRequest): AdditionSource {
    const part = this.roots.active() ? null : this.session.current()?.id ?? null;
    return {
      document: request.from === 'canon' || request.from === 'note' ? request.path ?? null : part,
      words: request.words.trim(),
      blockId: request.block ?? null,
      fromAi: request.from === 'chat',
      title: request.title ?? null,
    };
  }
}
