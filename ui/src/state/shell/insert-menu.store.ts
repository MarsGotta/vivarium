import { Injectable, computed, inject, signal, untracked } from '@angular/core';
import type { InsertOptions } from '../../editor/insert-menu';
import type { RootKind } from '../../editor/insert-state';
import { Engine } from '../../engine/engine.service';
import { DOCUMENT, INSERT_ITEMS, type InsertContext, type InsertId, type Named } from '../../rules/writing/insert';
import { relativeLink } from '../../rules/roots/roots';
import { AddToRoot } from '../roots/add-to-root.store';
import { ChatStore } from '../team/chat.store';
import { ConnectionsStore } from '../team/connections.store';
import { DictationStore } from '../language/dictation.store';
import { EditorBridge } from '../writing/editor-bridge';
import { RootCatalogueStore } from '../roots/root-catalogue.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What one text says of itself to the menu that inserts a block, and what it does with the blocks that are its own. */
export interface InsertText {
  /** The document the text is, or none while there is none. */
  readonly document: () => string | null;
  /** Whether it is a part of the tree and not a document or a root. */
  readonly part?: () => boolean;
  readonly media?: () => boolean;
  readonly scene?: { readonly run: () => void; readonly can: () => boolean };
  readonly comment?: () => void;
  readonly draft?: { readonly run: () => void; readonly can: () => boolean };
}

const MEDIA: readonly InsertId[] = ['image', 'gallery', 'video', 'audio', 'file'];
/** The blocks that need the roots and the branches of a work. */
const OF_WORK: readonly InsertId[] = ['mention', 'root', 'part', 'view'];

/** What the menu that inserts a block (P20) knows of the work, the same for every text of the app. */
@Injectable({ providedIn: 'root' })
export class InsertMenuStore {
  private readonly engine = inject(Engine);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootList = inject(RootCatalogueStore);
  private readonly chat = inject(ChatStore);
  private readonly connections = inject(ConnectionsStore);
  private readonly dictation = inject(DictationStore);
  private readonly bridge = inject(EditorBridge);
  private readonly addToRoot = inject(AddToRoot);
  private readonly recent = signal<readonly InsertId[]>([]);

  private readonly catalogue = computed(() => (this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : undefined));
  private readonly roots = computed<readonly Named[]>(() => {
    const catalogue = this.catalogue();
    const icons = new Map(catalogue?.types.map((type) => [type.id, type.icon]));
    return (catalogue?.roots ?? []).filter((root) => !root.malformed).map((root) => ({ id: root.id, label: root.name, also: root.aliases, icon: icons.get(root.typeId) ?? 'network' }));
  });
  private readonly parts = computed<readonly Named[]>(() => (this.openWork.work()?.nodes ?? []).filter((node) => !node.container).map((node) => ({ id: node.id, label: node.label, also: [node.short], icon: 'git-branch' })));
  private readonly kinds = computed<readonly RootKind[]>(() => {
    const catalogue = this.catalogue();
    return (catalogue?.types ?? [])
      .map((type) => ({ id: type.id, label: type.plural, icon: type.icon, count: catalogue?.roots.filter((root) => root.typeId === type.id).length ?? 0 }))
      .filter((kind) => kind.count > 0);
  });

  constructor() {
    void this.engine.recentBlocks(null).then((ids) => this.keep(ids)).catch(() => undefined);
  }

  /** The menu's options for one text. Every answer is read when the menu asks, and never makes an effect follow it. */
  options(text: InsertText): Partial<InsertOptions> {
    const nothing = (): void => undefined;
    return {
      context: () => untracked(() => this.context(text)),
      roots: () => untracked(this.roots),
      parts: () => untracked(this.parts),
      kinds: () => untracked(this.kinds),
      linkTo: (id) => relativeLink(untracked(text.document) ?? '', id),
      scene: text.scene?.run ?? nothing,
      comment: text.comment ?? nothing,
      draft: text.draft?.run ?? nothing,
      ask: () => this.chat.compose(),
      dictate: () => this.dictate(),
      // What the menu makes is born from the text she is writing, with it as its source («Añadir a una raíz»).
      createRoot: (name) => void this.addToRoot.create({ name: name ?? '' }),
      connect: () => this.connections.open(),
      used: (id) => this.use(id),
    };
  }

  /** Whether a hyphen that opens a line of a part is a dialogue's dash, as the kit says. */
  dash(): boolean {
    return untracked(() => this.openWork.work()?.insert?.dash === true);
  }

  private context(text: InsertText): InsertContext {
    const work = this.openWork.work();
    const connected = this.connected();
    return { ...DOCUMENT, part: text.part?.() === true, group: work?.insert?.group ?? null, leaf: work?.nodes.find((node) => !node.container)?.level ?? null, without: this.without(text), connected, recent: this.recent() };
  }

  /** The blocks this text has nothing to insert with. */
  private without(text: InsertText): Set<InsertId> {
    const scene = text.scene?.can() === true;
    const here: readonly (readonly [readonly InsertId[], boolean])[] = [
      [['scene'], scene],
      // In a text with scenes, the line that divides it is their break.
      [['rule'], !scene],
      [['comment'], text.comment !== undefined],
      // With no AI connected the menu shows it, off, and says how to connect one.
      [['draft'], text.draft !== undefined && text.part?.() === true && (text.draft.can() || !this.connected())],
      [MEDIA, text.media?.() === true],
      [OF_WORK, this.openWork.work() !== null],
    ];
    return new Set(here.flatMap(([ids, offered]) => (offered ? [] : ids)));
  }

  private connected(): boolean {
    return this.chat.connection.connected();
  }

  /** The words go where the caret is: the menu is in the text, which is the field in use. */
  private dictate(): void {
    this.dictation.toggle(null, this.bridge.editor?.dom() ?? null);
  }

  private use(id: InsertId): void {
    this.recent.update((ids) => [id, ...ids.filter((other) => other !== id)].slice(0, 2));
    void this.engine.recentBlocks(id).then((ids) => this.keep(ids)).catch(() => undefined);
  }

  private keep(ids: readonly string[]): void {
    this.recent.set(ids.flatMap((id) => INSERT_ITEMS.filter((item) => item.id === id).map((item) => item.id)));
  }
}
