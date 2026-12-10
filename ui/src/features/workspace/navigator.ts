import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, inject, signal } from '@angular/core';
import { KiIcon, KiIconButton, KiTab, KiTabPanel, KiTabs, KiTooltip } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { AddOption, BranchNode, RootType } from '../../engine/bindings';
import { addTip, branchHelp, levelsHeading, newBranchLabel, statusWord } from '../../rules/phrases';
import { type RowAction, indentOf, neighbour, rowKey } from '../../rules/tree';
import { WorkStore } from '../../state/work.store';
import { RootNavigator } from '../roots';

/** The navigator: the work's branches nested by level, and the «+» that adds one. */
@Component({
  selector: 'vv-navigator',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTab, KiTabPanel, KiTabs, KiTooltip, RootNavigator],
  templateUrl: './navigator.html',
  styleUrl: './navigator.css',
  host: {
    '(document:pointerdown)': 'closeMenuOutside($event)',
    '(document:keydown.escape)': 'closeMenu()',
  },
})
export class Navigator {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  protected readonly store = inject(WorkStore);
  protected readonly copy = es.navigator;
  protected readonly rootsTab = es.roots.tab;
  protected readonly menu = signal<AddOption[] | null>(null);

  private readonly levels = computed(() => this.store.work()?.levels ?? []);
  protected readonly heading = computed(() => levelsHeading(this.levels()));
  protected readonly help = computed(() => branchHelp(this.levels()));
  protected readonly addHelp = computed(() => addTip(this.levels()));
  protected readonly near = computed(() => fill(this.copy.near, { label: this.store.current()?.label ?? '' }));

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

  protected openRoot(id: string): void {
    void this.store.enterRoots(() => this.store.roots.open(id));
  }

  protected prepareRoot(kind: RootType): void {
    void this.store.enterRoots(() => {
      this.store.roots.prepare(kind);
      return Promise.resolve();
    });
  }

  protected toggle(node: BranchNode): void {
    this.store.toggle(node.id);
  }

  protected onKey(event: KeyboardEvent, node: BranchNode): void {
    const action = rowKey(event.key, node, this.isOpen(node));
    if (action === 'none') return;
    event.preventDefault();
    this.apply(action, node);
  }

  protected async toggleMenu(): Promise<void> {
    if (this.menu() !== null) {
      this.closeMenu();
      return;
    }
    this.menu.set(await this.store.optionsAround());
    afterNextRender(() => this.root.nativeElement.querySelector<HTMLElement>('.vv-mi')?.focus(), { injector: this.injector });
  }

  protected choose(option: AddOption): void {
    this.closeMenu();
    void this.store.addBranch(option);
  }

  protected closeMenu(): void {
    this.menu.set(null);
  }

  protected closeMenuOutside(event: Event): void {
    const target = event.target;
    if (this.menu() === null || !(target instanceof Node)) return;
    if (!this.root.nativeElement.querySelector('.tree-head')?.contains(target)) this.closeMenu();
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
