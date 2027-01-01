import { DestroyRef, Injectable, inject, signal } from '@angular/core';
import type { ProseEditor } from '../../../editor/prose-editor';
import { Engine } from '../../../engine/engine.service';
import { RootCatalogueStore } from '../../../state/roots/root-catalogue.store';
import { WorkStore } from '../../../state/writing/work.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

const RECALCULATE_AFTER = 250;

/** A link of the text as the hint over it needs it: what it names and where it sits in the pane. */
export interface LinkHint {
  readonly id: string;
  readonly kind: 'branch' | 'root';
  readonly label: string;
  readonly top: number;
  readonly left: number;
  readonly width: number;
  readonly height: number;
}

/**
 * The words of the Escaleta that name a branch («capítulo 12», «7 (II)», a title between quotes), underlined as links.
 * The engine resolves them from the tree; they are only drawn, so the file is never rewritten. In any other document
 * nothing is linked.
 */
@Injectable()
export class OutlineLinks {
  private readonly engine = inject(Engine);
  private readonly store = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootList = inject(RootCatalogueStore);
  private request = 0;
  private timer: number | undefined;
  private shown = '';
  private document: unknown = null;
  /** The link the pointer is over, and the one the caret is in. */
  readonly hovered = signal<LinkHint | null>(null);
  readonly caretIn = signal<LinkHint | null>(null);

  constructor() {
    inject(DestroyRef).onDestroy(() => {
      this.request++;
      window.clearTimeout(this.timer);
    });
  }

  /** Draws the links of the text the editor holds, or clears them when the document is not the Escaleta. */
  update(editor: ProseEditor, work: string, document: unknown, enabled: boolean): void {
    window.clearTimeout(this.timer);
    // A document that was just loaded starts with no link drawn.
    if (this.document !== document) this.shown = '';
    this.document = document;
    const request = ++this.request;
    if (!enabled) {
      this.shown = '';
      return;
    }
    this.timer = window.setTimeout(() => void this.draw(request, editor, work), RECALCULATE_AFTER);
  }

  /** Opens the branch a ⌘-click on a link names; a plain click only places the caret. */
  open(event: MouseEvent): boolean {
    const target = event.target instanceof Element ? event.target.closest<HTMLElement>('[data-outline-target]') : null;
    const id = target?.dataset['outlineTarget'];
    if (!id) return false;
    if (!event.metaKey) return false;
    event.preventDefault();
    this.follow(id, kindOf(target));
    return true;
  }

  /** Opens the branch of the link the caret is in (⌘↵). */
  openAtCaret(editor: ProseEditor): boolean {
    const link = editor.outline.linkAtCaret();
    const id = link?.dataset['outlineTarget'];
    if (!id) return false;
    this.follow(id, kindOf(link));
    return true;
  }

  /** Opens what a link names: the branch, or the root of the person a table cell lists. */
  follow(id: string, kind: 'branch' | 'root' = 'branch'): void {
    this.hovered.set(null);
    this.caretIn.set(null);
    if (kind === 'root') void this.store.openMentionRoot(id);
    else void this.store.openBranch(id);
  }

  over(event: Event, pane: HTMLElement): void {
    const link = event.target instanceof Element ? event.target.closest<HTMLElement>('[data-outline-target]') : null;
    this.hovered.set(link ? hint(link, pane) : null);
  }

  out(): void {
    this.hovered.set(null);
  }

  /** Shows the way to open a link while the caret sits inside it. */
  caret(editor: ProseEditor, pane: HTMLElement): void {
    const link = editor.outline.linkAtCaret();
    this.caretIn.set(link ? hint(link, pane) : null);
  }

  private async draw(request: number, editor: ProseEditor, work: string): Promise<void> {
    const blocks = editor.outline.texts();
    const key = blocks.map((block) => block.text).join('\n');
    const nodes = this.openWork.work()?.nodes ?? [];
    const roots = this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value().roots : [];
    const signature = `${key}\n${nodes.map((node) => node.id + node.label).join('|')}\n${roots.map((root) => root.id + root.name + root.aliases.join()).join('|')}`;
    if (signature === this.shown) return;
    try {
      const texts = blocks.map((block) => block.text);
      // The names of people are read in the cells of tables only: a list such as «Mollie y Lev» stands in a row.
      const [found, people] = await Promise.all([
        this.engine.outlineReferences(work, texts),
        this.engine.outlinePeople(work, blocks.map((block) => (block.cell ? block.text : ''))),
      ]);
      if (request !== this.request) return;
      const labels = new Map(nodes.map((node) => [node.id, node.label]));
      const names = new Map(roots.map((root) => [root.id, root.name]));
      editor.outline.show(blocks, found.map((list, at) => [
        ...list.map((link) => ({ start: link.start, end: link.end, kind: 'branch' as const, targetId: link.branchId, label: labels.get(link.branchId) ?? '' })),
        ...(people[at] ?? []).filter((person) => !list.some((link) => person.start < link.end && link.start < person.end))
          .map((person) => ({ start: person.start, end: person.end, kind: 'root' as const, targetId: person.rootId, label: names.get(person.rootId) ?? '' })),
      ]));
      this.shown = signature;
    } catch {
      // The next edit asks again.
    }
  }
}

function kindOf(link: HTMLElement | null): 'branch' | 'root' {
  return link?.dataset['outlineKind'] === 'root' ? 'root' : 'branch';
}

function hint(link: HTMLElement, pane: HTMLElement): LinkHint {
  const box = link.getBoundingClientRect();
  const area = pane.getBoundingClientRect();
  return {
    id: link.dataset['outlineTarget'] ?? '',
    kind: kindOf(link),
    label: link.dataset['outlineLabel'] ?? '',
    top: box.top - area.top + pane.scrollTop,
    left: box.left - area.left,
    width: box.width,
    height: box.height,
  };
}
