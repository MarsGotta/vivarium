import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, output, signal } from '@angular/core';
import { KiIcon, KiIconButton, KiInput, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import type { RootContext, RootSummary, RootType } from '../../engine/bindings';
import { rootGroups } from '../../rules/roots';
import { TemplatesStore } from '../../state/templates.store';
import { NewRootMenu, type MenuStep } from './new-root-menu';
import { WorkStore } from '../../state/work.store';
import { RootContextItems } from './root-context-items';
import { RootTree } from './root-tree';
import { Wait } from '../../shared/wait';

interface MenuEntry {
  readonly id: string;
  readonly label: string;
  readonly danger?: boolean;
}

interface ContextMenu {
  readonly root: RootSummary;
  readonly trigger: HTMLElement;
  readonly left: number;
  readonly top: number;
}

@Component({
  selector: 'vv-root-navigator',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [NewRootMenu, KiIcon, KiIconButton, KiInput, KiTooltip, RootContextItems, RootTree, Wait],
  templateUrl: './root-navigator.html',
  styleUrl: './root-navigator.css',
  host: {
    '(document:pointerdown)': 'closeOutside($event)',
    '(document:keydown.escape)': 'closeMenu(true)',
  },
})
export class RootNavigator {
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  private readonly work = inject(WorkStore);
  private readonly chat = inject(ChatStore);
  protected readonly roots = this.work.roots;
  protected readonly copy = es.roots;
  protected readonly query = signal('');
  protected readonly groupDraft = signal<string | null>(null);
  protected readonly menu = signal<MenuStep | null>(null);
  protected readonly context = signal<ContextMenu | null>(null);
  protected readonly catalogue = computed(() => this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : undefined);
  private readonly templates = inject(TemplatesStore);
  protected readonly groups = computed(() => rootGroups(this.catalogue(), this.query(), es.templates.without, this.groupDraft()));

  protected search(event: Event): void {
    if (event.target instanceof HTMLElement && 'value' in event.target && typeof event.target.value === 'string') {
      this.query.set(event.target.value);
    }
  }

  /** What went wrong opening or moving a root, said calmly under the search. */
  protected readonly issue = computed(() => {
    const issue = this.roots.issue();
    if (issue === 'open') return this.copy.openFailed;
    return issue === 'move' ? this.copy.moveFailed : null;
  });
  protected readonly menuTop = signal(0);
  protected readonly menuLeft = signal(0);

  /** Whether the «+» that adds a root is there: a blank one can always be made. */
  readonly canAdd = computed(() => this.catalogue() !== undefined);

  /** Opens the menu of new roots from outside, as «Nueva raíz…» of the macOS menu asks. */
  openAddMenu(): void {
    if (this.canAdd() && this.menu() === null) this.toggleMenu();
  }

  protected toggleMenu(): void {
    const open = this.menu() === null;
    this.closeMenu();
    if (!open) return;
    const button = this.element.nativeElement.querySelector<HTMLElement>('.root-add')?.getBoundingClientRect();
    if (button) {
      this.menuTop.set(button.bottom + 4);
      this.menuLeft.set(Math.max(8, Math.min(button.right + 2 - 246, window.innerWidth - 254)));
    }
    this.showMenu('add');
  }

  protected showMenu(menu: MenuStep): void {
    this.menu.set(menu);
    this.focusMenu();
  }

  /** A new root of a template, or a blank one. */
  protected make(templateId: string): void {
    const kind = this.templates.kind(templateId);
    if (kind) this.prepare(kind, null);
  }

  protected editTemplates(): void {
    this.closeMenu();
    void this.templates.open(null);
  }

  protected prepare(kind: RootType, groupId: string | null): void {
    this.closeMenu();
    void this.work.enterRoots(() => {
      this.roots.prepare(kind, groupId);
      return Promise.resolve();
    });
  }

  /** A root of the list was opened, so that a view standing in the centre gives way to it. */
  readonly opened = output<void>();

  protected open(id: string): void {
    this.closeMenu();
    void this.work.openMentionRoot(id).then(() => this.opened.emit());
  }

  protected async alias(id: string): Promise<void> {
    this.closeMenu();
    await this.work.openMentionRoot(id);
    if (this.roots.view()?.summary.id === id) this.roots.aliasRequest.set(id);
  }

  protected askAbout(root: RootSummary): string {
    return fill(this.copy.askAbout, { name: root.name });
  }

  /** What the root's menu offers, in the order MenusRaices draws it: a malformed root can only be opened. */
  protected menuItems(root: RootSummary): MenuEntry[] {
    const separator: MenuEntry = { id: 'separator', label: '' };
    const open: MenuEntry = { id: 'open', label: this.copy.open };
    if (root.malformed) return [open];
    return [
      open,
      { id: 'rename', label: this.copy.renameMenu },
      { id: 'alias', label: this.copy.addAliasMenu },
      ...(this.canRelate(root) ? [{ id: 'relate', label: this.newRelation(root) }] : []),
      separator,
      { id: 'map', label: this.copy.viewOnMap },
      { id: 'ask', label: this.askAbout(root) },
      { id: 'context', label: '' },
      { ...separator, id: 'separator' },
      root.deprecated
        ? { id: 'reactivate', label: this.copy.reactivateMenu }
        : { id: 'retire', label: this.copy.obsoleteMenu, danger: true },
      { id: 'delete', label: this.copy.deleteMenu, danger: true },
    ];
  }

  protected async setContext(root: RootSummary, context: RootContext): Promise<void> {
    this.closeMenu();
    await this.roots.setContext(root, context);
  }

  protected run(id: string, root: RootSummary): void {
    const actions: Record<string, () => unknown> = {
      open: () => this.open(root.id),
      rename: () => this.rename(root),
      alias: () => this.alias(root.id),
      relate: () => this.relate(root),
      map: () => this.onMap(root),
      ask: () => this.ask(root),
      reactivate: () => this.reactivate(root),
      retire: () => this.retire(root),
      delete: () => this.remove(root),
    };
    void actions[id]?.();
  }

  /** A relation starts from a root the kit lets others relate to. */
  protected canRelate(root: RootSummary): boolean {
    const kind = this.catalogue()?.types.find((type) => type.id === root.typeId);
    return Boolean(kind?.relationMember) && !root.deprecated;
  }

  protected newRelation(root: RootSummary): string {
    return fill(this.copy.newRelationMenu, { name: root.name });
  }

  protected relate(root: RootSummary): void {
    this.closeMenu();
    this.roots.dialog.set({ kind: 'relation', first: root.id, open: true });
  }

  protected retire(root: RootSummary): void {
    this.closeMenu();
    this.roots.dialog.set({ kind: 'obsolete', root });
  }

  protected remove(root: RootSummary): void {
    this.closeMenu();
    this.roots.dialog.set({ kind: 'delete', root });
  }

  protected async reactivate(root: RootSummary): Promise<void> {
    this.closeMenu();
    await this.work.enterRoots(() => this.roots.reactivate(root));
  }

  protected onMap(root: RootSummary): void {
    this.closeMenu();
    this.work.showOnMap(root.id);
  }

  protected ask(root: RootSummary): void {
    this.closeMenu();
    this.chat.askAboutRoot(root.name);
  }

  protected newGroup(type: string): void {
    this.closeMenu();
    this.clearSearch();
    this.groupDraft.set(type);
  }

  private clearSearch(): void {
    if (!this.query()) return;
    this.query.set('');
    const search = this.element.nativeElement.querySelector('ki-input');
    if (search && 'value' in search) search.value = '';
  }

  protected rename(root: RootSummary): void {
    this.closeMenu();
    this.roots.renameTarget.set(root);
  }

  protected rootMenu(root: RootSummary, trigger: HTMLElement): void {
    this.closeMenu();
    const row = trigger.getBoundingClientRect();
    this.context.set({ root, trigger, left: Math.min(row.left + 60, window.innerWidth - 250),
      top: Math.min(row.bottom, window.innerHeight - 100) });
    this.focusMenu();
  }

  private focusMenu(): void {
    afterNextRender(() => this.element.nativeElement.querySelector<HTMLElement>('.vv-mi')?.focus(), { injector: this.injector });
  }

  protected closeMenu(restoreFocus = false): void {
    const context = this.context();
    if (this.menu() && restoreFocus) this.element.nativeElement.querySelector<HTMLElement>('.root-add')?.focus();
    this.menu.set(null);
    this.context.set(null);
    if (restoreFocus) context?.trigger.focus();
  }

  protected closeOutside(event: Event): void {
    const target = event.target;
    if (!(target instanceof Element)) return;
    if (!target.closest('.root-nav-head, .root-context')) this.closeMenu();
  }

  protected moveFocus(event: KeyboardEvent, selector: string): void {
    if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
    const items = [...this.element.nativeElement.querySelectorAll<HTMLElement>(selector)];
    const at = items.findIndex((item) => item === event.target);
    if (at < 0) return;
    event.preventDefault();
    items[at + (event.key === 'ArrowUp' ? -1 : 1)]?.focus();
  }
}
