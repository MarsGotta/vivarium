import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, output, signal } from '@angular/core';
import { KiIcon, KiIconButton, KiInput, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ChatStore } from '../../state/team/chat.store';
import type { RootContext, RootSummary, RootType } from '../../engine/bindings';
import { rootGroups } from '../../rules/roots/roots';
import { TemplatesStore } from '../../state/roots/templates.store';
import { NewRootMenu, type MenuStep } from './new-root-menu';
import { RootStore } from '../../state/roots/root.store';
import { NewRootStore } from '../../state/roots/new-root.store';
import { RootCatalogueStore } from '../../state/roots/root-catalogue.store';
import { WorkStore } from '../../state/writing/work.store';
import { CentreStore } from '../../state/shell/centre.store';
import { RootContextItems } from './root-context-items';
import { RootTree } from './root-tree';
import { Wait } from '../../shared/wait';
import { MenuKeys } from '../../shared/menu-keys';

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
  imports: [MenuKeys, NewRootMenu, KiIcon, KiIconButton, KiInput, KiTooltip, RootContextItems, RootTree, Wait],
  templateUrl: './root-navigator.html',
  styleUrl: './root-navigator.css',
})
export class RootNavigator {
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly work = inject(WorkStore);
  private readonly centre = inject(CentreStore);
  private readonly rootStore = inject(RootStore);
  private readonly form = inject(NewRootStore);
  protected readonly rootList = inject(RootCatalogueStore);
  private readonly chat = inject(ChatStore);
  protected readonly roots = this.rootStore;
  protected readonly copy = es.roots;
  protected readonly query = signal('');
  protected readonly groupDraft = signal<string | null>(null);
  protected readonly menu = signal<MenuStep | null>(null);
  protected readonly context = signal<ContextMenu | null>(null);
  protected readonly catalogue = computed(() => this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : undefined);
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
  /** The «+» the menu of new roots hangs from. */
  protected readonly adder = signal<HTMLElement | null>(null);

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
    this.adder.set(this.element.nativeElement.querySelector<HTMLElement>('.root-add'));
    const button = this.adder()?.getBoundingClientRect();
    if (button) {
      this.menuTop.set(button.bottom + 4);
      this.menuLeft.set(Math.max(8, Math.min(button.right + 2 - 246, window.innerWidth - 254)));
    }
    this.menu.set('add');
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
      this.form.prepare(kind, groupId);
      return Promise.resolve();
    });
  }

  /** A root of the list was opened, so that a view standing in the centre gives way to it. */
  readonly opened = output<void>();

  protected open(id: string): void {
    this.closeMenu();
    void this.work.openMentionRoot(id).then((opened) => opened && this.opened.emit());
  }

  protected async alias(id: string): Promise<void> {
    this.closeMenu();
    await this.work.openMentionRoot(id);
    if (this.roots.view()?.summary.id === id) this.roots.askAlias(id);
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
        : { id: 'retire', label: this.copy.obsoleteMenu },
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
    this.roots.showDialog({ kind: 'relation', first: root.id, open: true });
  }

  protected retire(root: RootSummary): void {
    this.closeMenu();
    this.roots.showDialog({ kind: 'obsolete', root });
  }

  protected remove(root: RootSummary): void {
    this.closeMenu();
    this.roots.showDialog({ kind: 'delete', root });
  }

  protected async reactivate(root: RootSummary): Promise<void> {
    this.closeMenu();
    await this.work.enterRoots(() => this.roots.reactivate(root));
  }

  protected onMap(root: RootSummary): void {
    this.closeMenu();
    void this.centre.goTo({ kind: 'view', view: 'map', root: root.id });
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
    this.roots.askRename(root);
  }

  protected rootMenu(root: RootSummary, trigger: HTMLElement): void {
    this.closeMenu();
    const row = trigger.getBoundingClientRect();
    this.context.set({ root, trigger, left: Math.min(row.left + 60, window.innerWidth - 298),
      top: Math.min(row.bottom, window.innerHeight - 100) });
  }

  protected closeMenu(): void {
    this.menu.set(null);
    this.context.set(null);
  }
}
