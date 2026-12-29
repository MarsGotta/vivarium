import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, Injector, afterNextRender, computed, effect, inject, output, signal, untracked, viewChild } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchMove, BranchNode } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import type { ViewName } from '../../rules/history';
import { branchHelp, levelsHeading, statusWord } from '../../rules/phrases';
import { type BranchMenuItem, type RowAction, ancestorsOf, branchMenu, indentOf, neighbour, rowKey } from '../../rules/tree';
import { ChatStore } from '../../state/chat.store';
import { CloudStore } from '../../state/cloud.store';
import { BranchDialogs } from '../../state/branch-dialogs';
import { CommentsStore } from '../../state/comments.store';
import { MetricsStore } from '../../state/metrics.store';
import { ShellActions } from '../../state/shell-actions';
import { WorkStore } from '../../state/work.store';
import { WorkspaceViews } from '../../state/workspace-views';
import { FitLabel } from '../../shared/fit-label';
import { ArchivedBranches } from './archived-branches';
import { DeletedFiles } from './deleted-files';
import { BranchMenu } from './branch-menu';
import { NavigatorAdd } from './navigator-add';
import { NavigatorFooter } from './navigator-footer';
import { NavigatorModes } from './navigator-modes';
import { NavigatorNotebook } from './navigator-notebook';
import { type LateralMode, modeOfPlace } from './navigator-places';
import { NavigatorRoots } from './navigator-roots';
import { NavigatorTree } from './navigator-tree';
import { SceneList, SceneToggle } from './navigator-scenes';
import { resetLateralScroll, watchLateralScroll } from './navigator-scroll';

/** ⌥↑ and ⌥↓ move the branch that has the focus. */
function isAltArrow(event: KeyboardEvent): boolean {
  return event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey && (event.key === 'ArrowUp' || event.key === 'ArrowDown');
}

/**
 * The lateral, as PropLateral draws it: «Árbol» with the pages of the whole work, always on top; the three tabs under it
 * (Ramas to write, Raíces for its world, Cuaderno for its memory) with what each holds; and the menu of the author space at
 * its foot. It never goes away: the views open in the centre beside it.
 */
@Component({
  selector: 'vv-navigator',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [FitLabel, KiIcon, KiIconButton, KiTooltip, ArchivedBranches, BranchMenu, DeletedFiles, NavigatorAdd, NavigatorFooter, NavigatorModes, NavigatorNotebook, NavigatorRoots, NavigatorTree, SceneList, SceneToggle],
  templateUrl: './navigator.html',
  styleUrls: ['./navigator.css', './navigator-mode.css'],
  host: {
    '(document:keydown.escape)': 'cancel()',
    '(document:pointerdown)': 'closeOutside($event)',
  },
})
export class Navigator {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly store = inject(WorkStore);
  private readonly cloud = inject(CloudStore);
  protected readonly copy = es.navigator;
  private readonly views = inject(WorkspaceViews);
  private readonly metrics = inject(MetricsStore);
  /** A view of the work the lateral asks the workspace to open in the centre. */
  readonly view = output<ViewName>();
  /** A place the lateral opened, so that any view standing in the centre gives way to it. */
  readonly opened = output<void>();
  protected readonly mode = signal<LateralMode>('ramas');
  protected readonly searchCopy = es.search;
  protected readonly searching = this.views.searchOpen;

  protected search(): void {
    this.shell.run('search');
  }
  protected readonly chat = inject(ChatStore);
  private readonly comments = inject(CommentsStore);
  private readonly engine = inject(Engine);
  private readonly injector = inject(Injector);
  private readonly shell = inject(ShellActions);
  private readonly dialogs = inject(BranchDialogs);
  protected readonly menuCopy = es.branchMenu;
  /** The row whose menu is open, and where the menu stands. */
  private readonly roots = viewChild(NavigatorRoots);
  protected readonly menu = signal<{ node: BranchNode; trigger: HTMLElement; left: number; top: number } | null>(null);
  protected readonly menuItems = computed<BranchMenuItem[]>(() => {
    const open = this.menu();
    const nodes = this.store.work()?.nodes ?? [];
    return open ? branchMenu(open.node, nodes, { connected: this.chat.connection.connected() }) : [];
  });
  protected readonly dragged = signal<BranchNode | null>(null);
  protected readonly dropTarget = signal<{ id: string; kind: 'into' | 'before' | 'after' } | null>(null);
  protected readonly moveFailed = signal(false);

  protected readonly types = computed(() => this.store.work()?.types ?? []);
  protected readonly heading = computed(() => levelsHeading(this.types()));
  protected readonly help = computed(() => branchHelp(this.types()));

  /** Whether the kit has root types to offer: only then there is a root to add. */
  private readonly canAddRoot = computed(() => (this.store.roots.catalogue.hasValue() ? this.store.roots.catalogue.value()?.types?.length ?? 0 : 0) > 0);
  /** The tab the place the author is in belongs to: a page of the Árbol, the map and the metrics belong to none and leave it. */
  private readonly placeMode = computed<LateralMode | null>(() => modeOfPlace(this.store, this.views, this.metrics));

  constructor() {
    effect(() => {
      const mode = this.placeMode();
      if (mode) untracked(() => this.mode.set(mode));
    });
    // The headings that stay on top draw their shadow, and a line marks where the list scrolls under the modes (S38).
    const host = this.root.nativeElement;
    inject(DestroyRef).onDestroy(watchLateralScroll(host));
    effect(() => {
      this.mode();
      untracked(() => resetLateralScroll(host));
    });
    // «Nueva raíz…» of the macOS menu shows the roots mode and opens its menu of new roots.
    const release = this.shell.register('newRoot', () => {
      this.mode.set('raices');
      setTimeout(() => this.roots()?.openAddMenu(), 80);
    }, () => !this.store.editorBusy() && this.canAddRoot());
    inject(DestroyRef).onDestroy(release);
  }

  protected indent(node: BranchNode): number {
    return indentOf(node);
  }

  /** Only the parts say where they stand: the levels above them hold other branches and say nothing. */
  protected word(node: BranchNode): string | null {
    if (this.cloud.asked().has(`${this.store.work()?.id}/${node.id}`)) return es.cloud.twoVersions;
    return node.container ? null : statusWord(node);
  }

  /** Whether the row's menu, or the question one of its entries asked, is open: the row stays marked meanwhile (MenusEscribir). */
  protected asked(node: BranchNode): boolean {
    const dialog = this.dialogs.open();
    return this.menu()?.node.id === node.id || (dialog !== null && dialog.kind !== 'named' && dialog.node.id === node.id);
  }

  protected isOpen(node: BranchNode): boolean {
    return this.store.expanded().has(node.id);
  }

  /** Whether the row is what the centre shows: no root, page of the Cuaderno, view or page of the author stands over it. */
  protected isCurrent(node: BranchNode): boolean {
    return this.store.current()?.id === node.id && !this.store.roots.active() && !this.views.centreTaken();
  }

  protected toggleLabel(node: BranchNode): string {
    return fill(this.isOpen(node) ? this.copy.collapse : this.copy.expand, { label: node.label });
  }

  protected open(node: BranchNode): void {
    // Also when it is open already: the question put off about it comes back.
    this.cloud.bringBack(`${this.store.work()?.id}/${node.id}`);
    void this.store.activate(node).then(() => this.opened.emit());
  }

  protected toggle(node: BranchNode): void {
    this.store.toggle(node.id);
  }

  protected onKey(event: KeyboardEvent, node: BranchNode): void {
    if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) {
      this.rowMenu(event, node);
      return;
    }
    if (isAltArrow(event)) {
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
    this.closeMenu(true);
  }

  /** The «+» that shows on a container row: it adds the branch the kit puts inside it. */
  protected addInside(node: BranchNode): void {
    void this.store.addInside(node);
  }

  protected rowAddLabel(node: BranchNode): string {
    const first = node.typed ? this.types().find((kind) => kind.id === node.level.children[0]) : undefined;
    return first ? fill(this.copy.rowAdd, { noun: first.noun, label: node.label }) : fill(this.copy.rowAddGeneric, { label: node.label });
  }

  /** The tooltip of a row's title: its whole name, which the row may cut, and its type: «Víspera · El padre Fletcher · Tipo: víspera». */
  protected rowTitle(node: BranchNode): string {
    const type = node.typed ? fill(this.copy.typeOf, { type: node.level.noun }) : this.copy.noType;
    return fill(this.copy.rowTitle, { label: node.label, type });
  }

  protected rowMenu(event: Event, node: BranchNode): void {
    event.preventDefault();
    const row = event.currentTarget;
    if (!(row instanceof HTMLElement)) return;
    this.closeMenu();
    const box = row.getBoundingClientRect();
    this.menu.set({
      node,
      trigger: row.querySelector<HTMLElement>('.vv-row-open') ?? row,
      left: Math.max(8, Math.min(box.left + 60, window.innerWidth - 250)),
      top: Math.max(8, Math.min(box.bottom, window.innerHeight - 330)),
    });
    afterNextRender(() => this.root.nativeElement.querySelector<HTMLElement>('.branch-menu .vv-mi')?.focus(), { injector: this.injector });
  }

  protected closeMenu(restoreFocus = false): void {
    const open = this.menu();
    this.menu.set(null);
    if (restoreFocus && open) open.trigger.focus();
  }

  protected closeOutside(event: Event): void {
    if (this.menu() && event.target instanceof Element && !event.target.closest('.branch-menu')) this.closeMenu();
  }

  protected menuKey(event: KeyboardEvent): void {
    if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
    const items = [...this.root.nativeElement.querySelectorAll<HTMLElement>('.branch-menu .vv-mi')];
    const at = items.findIndex((item) => item === event.target);
    if (at < 0) return;
    event.preventDefault();
    items[(at + (event.key === 'ArrowUp' ? -1 : 1) + items.length) % items.length]?.focus();
  }

  /** An entry of the row menu: each one runs what the same action does elsewhere. */
  protected choose(item: BranchMenuItem): void {
    const open = this.menu();
    if (!open || item.blocked) return;
    const node = open.node;
    this.closeMenu(item.id === 'open');
    if (item.id === 'open') void this.store.activate(node).then(() => this.opened.emit());
    else if (item.id === 'after') void this.addAfter(node);
    else if (item.id === 'rename') this.dialogs.show({ kind: 'rename', node });
    else if (item.id === 'type') this.dialogs.show({ kind: 'type', node });
    else if (item.id === 'archive') this.dialogs.show({ kind: 'archive', node });
    else if (item.id === 'delete') this.dialogs.show({ kind: 'delete', node });
    else if (item.id === 'reveal') void this.reveal(node);
    else void this.act(node, item.id);
  }

  /** Draft, review and publish work on the open branch: the row's branch opens first. */
  private async act(node: BranchNode, id: 'draft' | 'review' | 'publish' | 'outputs'): Promise<void> {
    await this.store.openBranch(node.id);
    if (this.store.current()?.id === node.id) this.shell.run(id);
  }

  private async reveal(node: BranchNode): Promise<void> {
    const workId = this.store.work()?.id;
    if (workId) await this.engine.revealInFinder({ kind: 'branch', workId, branchId: node.id }).catch(() => this.moveFailed.set(true));
  }

  /** «Nueva … después»: another branch of the same type in the same container, next to this one. */
  private async addAfter(node: BranchNode): Promise<void> {
    const nodes = this.store.work()?.nodes ?? [];
    const parent = nodes.find((row) => row.id === node.parentId);
    const added = await this.store.addBranch({
      parent: parent ? { id: parent.id, label: parent.label, number: '', level: parent.level, folder: true } : null,
      level: node.typed ? node.level : null,
      suggested: false,
    });
    const last = nodes.filter((row) => row.parentId === node.parentId).at(-1);
    if (added && last?.id !== node.id) await this.placeAfter(added, node.id);
  }

  /** Puts a branch just made right after `target`, when it can move there. */
  private async placeAfter(added: string, target: string): Promise<void> {
    const placed = this.store.work()?.nodes.find((row) => row.id === added);
    if (placed?.movable) await this.store.moveBranch(placed, { kind: 'after', target }).catch(() => undefined);
  }

  protected menuLabel(node: BranchNode): string {
    return fill(this.menuCopy.label, { label: node.label });
  }

  /** Whether `node` is the dragged branch or sits anywhere inside it: nothing goes into itself. */
  private insideSource(source: BranchNode, node: BranchNode): boolean {
    return source.id === node.id || ancestorsOf(this.store.work()?.nodes ?? [], node.id).includes(source.id);
  }

  /** A branch can go anywhere but into itself or what it holds: onto the top of a row it goes before, onto the foot after, between into. */
  private dropKind(event: DragEvent, node: BranchNode): 'into' | 'before' | 'after' | null {
    const source = this.dragged();
    if (!source || this.insideSource(source, node) || !(event.currentTarget instanceof HTMLElement)) return null;
    const rect = event.currentTarget.getBoundingClientRect();
    const at = (event.clientY - rect.top) / rect.height;
    if (at >= 0.75) return 'after';
    if (at <= 0.25) return node.status === 'published' ? null : 'before';
    return source.parentId !== node.id ? 'into' : null;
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
