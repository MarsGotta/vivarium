import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, signal } from '@angular/core';
import { KiIcon, KiIconButton, KiInput, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import type { RootSummary, RootType } from '../../engine/bindings';
import { rootGroups } from '../../rules/roots';
import { WorkStore } from '../../state/work.store';
import { RootTree } from './root-tree';

interface ContextMenu {
  readonly root: RootSummary;
  readonly trigger: HTMLElement;
  readonly left: number;
  readonly top: number;
}

@Component({
  selector: 'vv-root-navigator',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiInput, KiTooltip, RootTree],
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
  protected readonly menu = signal<'add' | 'group' | null>(null);
  protected readonly context = signal<ContextMenu | null>(null);
  protected readonly kit = computed(() => this.roots.kitName());
  protected readonly catalogue = computed(() => this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : undefined);
  protected readonly groups = computed(() => rootGroups(this.catalogue(), this.query(), this.copy.other, this.groupDraft()));

  protected search(event: Event): void {
    if (event.target instanceof HTMLElement && 'value' in event.target && typeof event.target.value === 'string') {
      this.query.set(event.target.value);
    }
  }

  protected readonly menuTop = signal(0);
  protected readonly menuLeft = signal(0);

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

  protected showMenu(menu: 'add' | 'group'): void {
    this.menu.set(menu);
    this.focusMenu();
  }

  protected choose(kind: RootType): void {
    if (this.menu() === 'group') this.newGroup(kind.id);
    else this.prepare(kind, null);
  }

  protected prepare(kind: RootType, groupId: string | null): void {
    this.closeMenu();
    void this.work.enterRoots(() => {
      this.roots.prepare(kind, groupId);
      return Promise.resolve();
    });
  }

  protected open(id: string): void {
    this.closeMenu();
    void this.work.openMentionRoot(id);
  }

  protected async alias(id: string): Promise<void> {
    this.closeMenu();
    await this.work.openMentionRoot(id);
    if (this.roots.view()?.summary.id === id) this.roots.aliasRequest.set(id);
  }

  protected askAbout(root: RootSummary): string {
    return fill(this.copy.askAbout, { name: root.name });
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
