import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, input, output, signal } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootGroup, RootSummary, RootType } from '../../engine/bindings';
import type { RootTypeRows } from '../../rules/roots';
import { WorkStore } from '../../state/work.store';
import { RootGroupName } from './root-group-name';
import { RootFolder } from './root-folder';

@Component({
  selector: 'vv-root-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, NgTemplateOutlet, RootGroupName, RootFolder],
  templateUrl: './root-tree.html',
  styleUrl: './root-tree.css',
})
export class RootTree {
  readonly groups = input.required<readonly RootTypeRows[]>();
  readonly groupDraft = input<string | null>(null);
  readonly draftClosed = output<void>();
  readonly selected = output<string>();
  readonly groupCreated = output<string>();
  readonly template = output<{ kind: RootType; groupId: string }>();
  readonly menu = output<{ root: RootSummary; trigger: HTMLElement }>();
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  private readonly work = inject(WorkStore);
  protected readonly roots = this.work.roots;
  protected readonly openedRootId = computed(() => this.roots.view()?.summary.id);
  protected readonly copy = es.roots;
  protected readonly dragging = signal<RootSummary | null>(null);
  protected readonly target = signal<string | null>(null);
  private readonly insertion = signal<{ id: string; before: boolean } | null>(null);

  protected insertionAt(id: string, before: boolean): boolean {
    const target = this.insertion();
    return target?.id === id && target.before === before;
  }

  protected clearInsertion(): void {
    this.insertion.set(null);
  }

  protected rootMenu(event: Event, root: RootSummary): void {
    if (!(event.currentTarget instanceof HTMLElement)) return;
    event.preventDefault();
    this.menu.emit({ root, trigger: event.currentTarget });
  }

  protected rowKey(event: KeyboardEvent, root: RootSummary): void {
    if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) {
      this.rootMenu(event, root);
    } else if (event.altKey && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
      this.moveByKey(event, root);
    } else {
      this.moveFocus(event);
    }
  }

  private moveByKey(event: KeyboardEvent, root: RootSummary): void {
    event.preventDefault();
    if (root.malformed) return;
    const type = this.groups().find((group) => group.id === root.typeId);
    const rows = root.groupId === null ? type?.roots : type?.groups.find((group) => group.id === root.groupId)?.roots;
    const siblings = (rows ?? []).filter((row) => !row.malformed);
    const index = siblings.findIndex((row) => row.id === root.id);
    const before = event.key === 'ArrowUp';
    const neighbor = siblings[index + (before ? -1 : 1)];
    if (neighbor && event.currentTarget instanceof HTMLElement) {
      this.reorder(root, neighbor, before, event.currentTarget);
    }
  }

  protected drag(event: DragEvent, root: RootSummary): void {
    if (!event.dataTransfer) return;
    this.dragging.set(root);
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData('text/plain', root.name);
    const grip = event.currentTarget;
    if (grip instanceof HTMLElement && grip.parentElement) event.dataTransfer.setDragImage(grip.parentElement, 12, 14);
  }

  protected hover(event: DragEvent, group: RootGroup): void {
    const root = this.dragging();
    if (root?.typeId !== group.typeId || root.groupId === group.id) return;
    event.preventDefault();
    this.target.set(group.id);
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
  }

  protected hoverRow(event: DragEvent, row: RootSummary): void {
    const root = this.dragging();
    if (!root || !this.canReorder(root, row)) return;
    if (!(event.currentTarget instanceof HTMLElement)) return;
    event.preventDefault();
    event.stopPropagation();
    const bounds = event.currentTarget.getBoundingClientRect();
    this.insertion.set({ id: row.id, before: event.clientY < bounds.top + bounds.height / 2 });
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
  }

  protected dropRow(event: DragEvent, row: RootSummary): void {
    const root = this.dragging();
    const target = this.insertion();
    if (!root || !target || target.id !== row.id || !this.canReorder(root, row)) return;
    event.preventDefault();
    event.stopPropagation();
    this.endDrag();
    this.reorder(root, row, target.before);
  }

  private canReorder(root: RootSummary, row: RootSummary): boolean {
    return !row.malformed && root.id !== row.id && root.typeId === row.typeId && root.groupId === row.groupId;
  }

  private reorder(root: RootSummary, row: RootSummary, before: boolean, focused?: HTMLElement): void {
    void this.work.enterRoots(async () => {
      await this.roots.reorder(root.id, row.id, before);
      if (focused) this.restoreRowFocus(focused);
    });
  }

  private restoreRowFocus(row: HTMLElement): void {
    afterNextRender(() => {
      if (row.isConnected && row.ownerDocument.activeElement === row.ownerDocument.body) row.focus();
    }, { injector: this.injector });
  }

  protected drop(event: DragEvent, group: RootGroup): void {
    const root = this.dragging();
    this.endDrag();
    if (root?.typeId !== group.typeId || root.groupId === group.id) return;
    event.preventDefault();
    this.moveRoot(root, group);
  }

  protected endDrag(): void {
    this.dragging.set(null);
    this.target.set(null);
    this.insertion.set(null);
  }

  private moveRoot(root: RootSummary, group: RootGroup): void {
    void this.work.moveRootToGroup(root, group.id);
  }

  protected label(pattern: string, value: string): string {
    return fill(pattern, { group: value, type: value });
  }

  private moveFocus(event: KeyboardEvent): void {
    if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
    const items = [...this.element.nativeElement.querySelectorAll<HTMLElement>('.root-row')];
    const at = items.findIndex((item) => item === event.target);
    if (at < 0) return;
    event.preventDefault();
    items[at + (event.key === 'ArrowUp' ? -1 : 1)]?.focus();
  }
}
