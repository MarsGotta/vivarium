import { ChangeDetectionStrategy, Component, computed, inject, input, output, viewChild } from '@angular/core';
import type { WorkSummary } from '../../engine/bindings';
import { openedLine, treeLine } from '../../rules/library/library';
import { TreesStore } from '../../state/library/trees.store';
import { TreeMenu } from './tree-menu';
import { TreeName } from './tree-name';
import { TreeStateButton } from './tree-state';

/** A tree in the group of what it is at (BibliotecaEstado). */
@Component({
  selector: 'vv-tree-row',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TreeMenu, TreeName, TreeStateButton],
  template: `
    <h2><vv-tree-name [work]="work()" (opened)="opened.emit()" /></h2>
    <span class="line">{{ line() }}</span>
    <span class="line">{{ used() }}</span>
    <span class="ways"><vv-tree-state [work]="work()" [named]="true" /><vv-tree-menu [work]="work()" (opened)="opened.emit()" /></span>
  `,
  styles: `
    :host { position: relative; display: grid; grid-template-columns: minmax(0, 1fr) 250px 160px auto; gap: 16px; align-items: center; min-height: 52px; border-top: 1px solid var(--vv-line); }
    h2 { min-width: 0; margin: 0; font-family: var(--vv-font-prose); font-size: 18px; line-height: 24px; font-weight: 500; }
    .line { font-size: 12px; line-height: 18px; color: var(--vv-ink-3); }
    .ways { position: relative; z-index: 1; display: flex; align-items: center; gap: 4px; }
  `,
  host: { role: 'group', '[attr.aria-label]': 'work().title', '[attr.data-tree]': 'work().id', '(contextmenu)': 'menu().show($event)', '(keydown)': 'menu().key($event)' },
})
export class TreeRow {
  readonly work = input.required<WorkSummary>();
  readonly opened = output();
  protected readonly menu = viewChild.required(TreeMenu);
  private readonly trees = inject(TreesStore);
  protected readonly line = computed(() => treeLine(this.work(), true));
  protected readonly used = computed(() => openedLine(this.work().openedAt, this.trees.now()));
}
