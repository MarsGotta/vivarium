import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, afterRenderEffect, computed, effect, inject, input, output, signal, untracked } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootGroup, RootSummary, RootType } from '../../engine/bindings';
import { type RootTypeRows, openByDefault } from '../../rules/roots/roots';
import { RootFolds } from '../../state/roots/root-folds';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';
import { EngineWritesStore } from '../../state/writing/engine-writes.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { CentreStore } from '../../state/shell/centre.store';
import { dragSlip } from '../../shared/drag-slip';
import { MediaImage } from '../../shared/media-image';
import { RootGroupName } from './root-group-name';
import { RootFolder } from './root-folder';
import { RootRowName } from './root-row-name';

/**
 * The roots each open type lists before the rest fold into «N más»: with the board's 29 px pitch, two for each of the two types
 * that start open leave every type, down to the last, in sight on a 900 px window; a «1 más» would take the room of the root
 * it hides, so that root shows instead.
 */
const SHOWN = 2;

/** Whether the list rests in the middle of another type or of the views: one of their headings stays on top. */
function restsInOther(list: HTMLElement, group: HTMLElement): boolean {
  if (list.scrollTop <= 0) return false;
  const top = list.getBoundingClientRect().top;
  return [...list.querySelectorAll<HTMLElement>('.vv-group-h, .groups > .vv-side-h')].some((heading) => {
    const line = top + (Number.parseFloat(getComputedStyle(heading).top) || 0);
    return !group.contains(heading) && Math.abs(heading.getBoundingClientRect().top - line) < 1;
  });
}

/**
 * Brings the open root's row into sight when it, or its type's heading, is out of sight, or when the list rests in the
 * middle of another type: the list then rests with the heading right under the headings that stay on top (the search and
 * «Fuente de la verdad»), so the type reads whole from its start; a row too far down its type rests whole at the foot (T10).
 */
function revealRow(row: HTMLElement): void {
  const list = row.closest<HTMLElement>('.scroll');
  const group = row.closest<HTMLElement>('.root-group');
  const heading = group?.querySelector<HTMLElement>('.vv-group-h');
  if (!list || !group || !heading) return;
  const frame = list.getBoundingClientRect();
  const line = frame.top + (Number.parseFloat(getComputedStyle(heading).top) || 0);
  const box = row.getBoundingClientRect();
  const head = heading.getBoundingClientRect();
  const still = !restsInOther(list, group) && box.top >= line + head.height - 0.5 && box.bottom <= frame.bottom + 0.5 && head.top >= line - 0.5;
  if (!still) list.scrollTop = Math.round(restingPlace(list, group, box.bottom - frame.bottom, line));
  // The lateral then settles where it rests, as after any scrolling: no row half hidden, no sliver at the foot.
  else list.dispatchEvent(new Event('scroll'));
}

/**
 * Where the list rests: the start of the row's own type right under the headings that stay on top, or, near the end of the
 * list where it cannot scroll that far, the start of the nearest type above it from which the row is still in sight; a
 * row too far down its type rests whole at the foot. `below` is how far the row's foot is under the list's foot now.
 */
function restingPlace(list: HTMLElement, group: HTMLElement, below: number, line: number): number {
  const most = list.scrollHeight - list.clientHeight;
  const groups = [...list.querySelectorAll<HTMLElement>('.root-group')];
  for (const candidate of groups.slice(0, groups.indexOf(group) + 1).reverse()) {
    const place = list.scrollTop + candidate.getBoundingClientRect().top - line;
    if (place <= most + 0.5 && below - (place - list.scrollTop) <= 0.5) return Math.max(0, place);
  }
  return list.scrollTop + below;
}

@Component({
  selector: 'vv-root-tree',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, MediaImage, NgTemplateOutlet, RootGroupName, RootFolder, RootRowName],
  templateUrl: './root-tree.html',
  styleUrl: './root-tree.css',
})
export class RootTree {
  readonly groups = input.required<readonly RootTypeRows[]>();
  readonly groupDraft = input<string | null>(null);
  /** Every root shows, as when the author searches. */
  readonly everything = input(false);
  readonly draftClosed = output<void>();
  readonly selected = output<string>();
  readonly groupCreated = output<string>();
  readonly template = output<{ kind: RootType; groupId: string }>();
  readonly menu = output<{ root: RootSummary; trigger: HTMLElement }>();
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  private readonly work = inject(WorkStore);
  private readonly writes = inject(EngineWritesStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootStore = inject(RootStore);
  protected readonly roots = this.rootStore;
  private readonly centre = inject(CentreStore);
  protected readonly openedRootId = computed(() => this.roots.view()?.summary.id);
  /** The root whose page is in the centre: a view or a page standing over it leaves its row unmarked (one selected row). */
  protected readonly currentRootId = computed(() => (this.centre.taken() || this.roots.notebookOpen() ? null : this.openedRootId() ?? null));
  protected readonly copy = es.roots;
  protected readonly dragging = signal<RootSummary | null>(null);
  private readonly folds = inject(RootFolds);
  private readonly workId = computed(() => this.openWork.id() ?? '');
  /** The types open in the lateral: Personajes and Relaciones the first time, then what the author left (S37). */
  private readonly opened = computed(() => this.folds.open(this.workId(), openByDefault(this.groups())));

  private readonly unfolded = signal<ReadonlySet<string>>(new Set());

  constructor() {
    // A root opened from anywhere (Quién sabe qué, the map, a mention) shows where it lives: its type opens (S19)...
    effect(() => {
      const id = this.currentRootId();
      const type = id ? this.groups().find((group) => group.roots.some((root) => root.id === id) || group.groups.some((folder) => folder.roots.some((root) => root.id === id))) : undefined;
      if (type && untracked(() => this.collapsed(type.id))) untracked(() => this.folds.set(this.workId(), type.id, true, this.opened()));
    });
    // ...and its row comes into sight with its type's heading, whatever was folded (T10).
    afterRenderEffect(() => {
      const id = this.currentRootId();
      if (!id) return;
      this.opened();
      const row = this.element.nativeElement.querySelector<HTMLElement>(`.root-row[data-root="${CSS.escape(id)}"]`);
      if (row) revealRow(row);
    });
  }

  /** The roots a type lists: the first few, then «N más»; the one that is open always shows, and a search shows all. */
  protected shown(group: RootTypeRows): readonly RootSummary[] {
    if (this.everything() || this.unfolded().has(group.id) || group.roots.length <= SHOWN + 1) return group.roots;
    const opened = this.openedRootId();
    return group.roots.filter((root, at) => at < SHOWN || root.id === opened);
  }

  /** The type a row's «+» adds a group to: the one it lists, none for a row that gathers several. */
  protected addType(group: RootTypeRows): string | null {
    return group.members.length === 1 ? group.members[0]?.id ?? null : null;
  }

  /** The type of the row whose group the author is naming right now, if it is this row's. */
  protected draftType(group: RootTypeRows): string | null {
    const draft = this.groupDraft();
    return draft !== null && group.members.some((kind) => kind.id === draft) ? draft : null;
  }

  /** The type of a root or of a group of the row, which a row that gathers several types lists each with its own icon. */
  protected kindFor(group: RootTypeRows, typeId: string): RootType | undefined {
    return group.members.find((kind) => kind.id === typeId);
  }

  protected hiddenCount(group: RootTypeRows): number {
    return group.roots.length - this.shown(group).length;
  }

  protected moreLabel(group: RootTypeRows): string {
    return fill(this.copy.moreRoots, { count: String(this.hiddenCount(group)) });
  }

  protected unfold(id: string): void {
    this.unfolded.set(new Set([...this.unfolded(), id]));
  }

  /** Whether a type is folded; a search shows every type open, so that what it finds can be seen. */
  protected collapsed(id: string): boolean {
    return !this.everything() && !this.opened().has(id);
  }

  /** What a root that cannot be read says on its row. */
  protected markOf(root: RootSummary): string | null {
    return root.malformed ? this.copy.malformedMark : null;
  }

  protected labelOf(root: RootSummary): string | null {
    return root.malformed ? `${root.name} · ${this.copy.malformedMark}` : null;
  }

  protected popupOf(root: RootSummary): string | null {
    return root.malformed ? null : 'menu';
  }

  protected chevron(id: string): string {
    return this.collapsed(id) ? 'chevron-right' : 'chevron-down';
  }

  protected toggle(id: string): void {
    this.folds.set(this.workId(), id, this.collapsed(id), this.opened());
  }

  /** How many roots the type holds, the ones in its groups too. */
  protected total(group: RootTypeRows): number {
    return group.roots.length + group.groups.reduce((sum, folder) => sum + folder.roots.length, 0);
  }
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
    const type = this.groups().find((group) => group.members.some((kind) => kind.id === root.typeId));
    const rows = root.groupId === null ? type?.roots : type?.groups.find((group) => group.id === root.groupId)?.roots;
    const siblings = (rows ?? []).filter((row) => !row.malformed && row.typeId === root.typeId);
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
    const row = grip instanceof HTMLElement ? grip.parentElement : null;
    if (row) dragSlip(event.dataTransfer, row, { name: root.name, width: 160, marks: [row.querySelector('.vv-grip ki-icon'), row.querySelector('vv-media-image :is(ki-icon, img)')] });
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
    void this.writes.moveRootToGroup(root, group.id);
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
