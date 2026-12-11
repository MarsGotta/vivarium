import { ChangeDetectionStrategy, Component, ElementRef, computed, effect, inject, signal } from '@angular/core';
import { KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiTab, KiTabPanel, KiTabs, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { AddOption, BranchMove, BranchNode } from '../../engine/bindings';
import { addTip, branchHelp, levelsHeading, newBranchLabel, statusWord } from '../../rules/phrases';
import { type RowAction, indentOf, neighbour, rowKey } from '../../rules/tree';
import { ChatStore } from '../../state/chat.store';
import { CommentsStore } from '../../state/comments.store';
import { WorkStore } from '../../state/work.store';
import { RootNavigator } from '../roots';
import { NavigatorDocuments } from './navigator-documents';
import { NavigatorFooter } from './navigator-footer';

/** The navigator: the work's branches nested by level, and the «+» that adds one. */
@Component({
  selector: 'vv-navigator',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuGroup, KiMenuItem, KiTab, KiTabPanel, KiTabs, KiTooltip, NavigatorDocuments, NavigatorFooter, RootNavigator],
  templateUrl: './navigator.html',
  styleUrl: './navigator.css',
  host: {
    '(document:keydown.escape)': 'cancel()',
  },
})
export class Navigator {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly store = inject(WorkStore);
  protected readonly copy = es.navigator;
  protected readonly rootsTab = es.roots.tab;
  protected readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  /** Where a branch can be added, around the open one: kept current so the menu opens at once. */
  protected readonly options = signal<AddOption[]>([]);

  protected readonly dragged = signal<BranchNode | null>(null);
  protected readonly dropTarget = signal<{ id: string; kind: 'into' | 'before' | 'after' } | null>(null);
  protected readonly moveFailed = signal(false);

  private readonly levels = computed(() => this.store.work()?.levels ?? []);
  protected readonly heading = computed(() => levelsHeading(this.levels()));
  protected readonly help = computed(() => branchHelp(this.levels()));
  protected readonly addHelp = computed(() => addTip(this.levels()));
  protected readonly near = computed(() => fill(this.copy.near, { label: this.store.current()?.label ?? '' }));

  constructor() {
    effect((onCleanup) => {
      let current = true;
      onCleanup(() => { current = false; });
      void this.store.optionsAround().then((options) => {
        if (current) this.options.set(options);
      }).catch(() => undefined);
    });
  }

  protected indent(node: BranchNode): number {
    return indentOf(node);
  }

  protected word(node: BranchNode): string | null {
    return statusWord(node);
  }

  protected isOpen(node: BranchNode): boolean {
    return this.store.expanded().has(node.id);
  }

  protected isCurrent(node: BranchNode): boolean {
    return this.store.current()?.id === node.id;
  }

  protected toggleLabel(node: BranchNode): string {
    return fill(this.isOpen(node) ? this.copy.collapse : this.copy.expand, { label: node.label });
  }

  protected optionLabel(option: AddOption): string {
    return newBranchLabel(option);
  }

  protected optionKey(option: AddOption): string {
    return `${option.parent?.id ?? ''}/${option.level.id}`;
  }

  protected open(node: BranchNode): void {
    void this.store.activate(node);
  }

  protected toggle(node: BranchNode): void {
    this.store.toggle(node.id);
  }

  protected onKey(event: KeyboardEvent, node: BranchNode): void {
    if (event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey &&
        (event.key === 'ArrowUp' || event.key === 'ArrowDown')) {
      event.preventDefault();
      if (node.movable) void this.move(node, { kind: event.key === 'ArrowUp' ? 'up' : 'down' });
      return;
    }
    const action = rowKey(event.key, node, this.isOpen(node));
    if (action === 'none') return;
    event.preventDefault();
    this.apply(action, node);
  }

  protected dragStart(event: DragEvent, node: BranchNode): void {
    if (!node.movable || this.store.editorBusy() || !event.dataTransfer) {
      event.preventDefault();
      return;
    }
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData('text/plain', node.label);
    if (event.currentTarget instanceof HTMLElement) {
      const row = event.currentTarget.closest<HTMLElement>('.vv-row');
      if (row) event.dataTransfer.setDragImage(row, 10, row.offsetHeight / 2);
    }
    this.dragged.set(node);
    this.moveFailed.set(false);
  }

  protected dragOver(event: DragEvent, node: BranchNode): void {
    const kind = this.dropKind(event, node);
    if (!kind) {
      this.dropTarget.set(null);
      return;
    }
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    this.dropTarget.set({ id: node.id, kind });
  }

  protected dragLeave(event: DragEvent, node: BranchNode): void {
    if (event.currentTarget instanceof HTMLElement && event.relatedTarget instanceof Node &&
        event.currentTarget.contains(event.relatedTarget)) return;
    if (this.dropTarget()?.id === node.id) this.dropTarget.set(null);
  }

  protected drop(event: DragEvent, node: BranchNode): void {
    const source = this.dragged();
    const kind = this.dropKind(event, node);
    this.endDrag();
    if (!source || !kind) return;
    event.preventDefault();
    void this.move(source, { kind, target: node.id });
  }

  protected endDrag(): void {
    this.dragged.set(null);
    this.dropTarget.set(null);
  }

  protected cancel(): void {
    this.endDrag();
  }

  /** The kit's level directly above the node's: the only container it can be dropped into. */
  private levelAbove(node: BranchNode): string | undefined {
    const levels = this.levels();
    return levels[levels.findIndex((level) => level.id === node.level.id) - 1]?.id;
  }

  private dropKind(event: DragEvent, node: BranchNode): 'into' | 'before' | 'after' | null {
    const source = this.dragged();
    if (!source || source.id === node.id || !(event.currentTarget instanceof HTMLElement)) return null;
    if (node.container) return source.parentId !== node.id && this.levelAbove(source) === node.level.id ? 'into' : null;
    if (source.level.id !== node.level.id) return null;
    const rect = event.currentTarget.getBoundingClientRect();
    if (event.clientY >= rect.top + rect.height / 2) return 'after';
    return node.status === 'published' ? null : 'before';
  }

  private async move(node: BranchNode, action: BranchMove): Promise<void> {
    this.moveFailed.set(false);
    try {
      const id = await this.store.moveBranch(node, action);
      if (id) requestAnimationFrame(() => this.focusRow(this.store.rows().find((row) => row.id === id) ?? null));
    } catch {
      this.moveFailed.set(true);
    }
  }

  /** What the «+» menu chose: a place for a new branch, or the outline asked of the AI. */
  protected chosen(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    if (value === 'outline') {
      this.chat.setText(es.editor.outlinePrompt);
      this.comments.tab.set('chat');
      return;
    }
    const option = this.options().find((candidate) => this.optionKey(candidate) === value);
    if (option) void this.store.addBranch(option);
  }

  private apply(action: Exclude<RowAction, 'none'>, node: BranchNode): void {
    if (action === 'expand') this.store.expand(node.id);
    else if (action === 'collapse') this.store.collapse(node.id);
    else this.focusRow(action === 'parent' ? this.parentOf(node) : neighbour(this.store.rows(), node.id, action === 'next' ? 1 : -1));
  }

  private parentOf(node: BranchNode): BranchNode | null {
    return this.store.rows().find((row) => row.id === node.parentId) ?? null;
  }

  private focusRow(node: BranchNode | null): void {
    if (node === null) return;
    const opener = this.root.nativeElement.querySelector<HTMLElement>(`[data-branch="${CSS.escape(node.id)}"] .vv-row-open`);
    opener?.focus();
  }
}
