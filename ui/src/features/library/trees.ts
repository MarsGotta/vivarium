import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { LibraryOrder, WorkSummary } from '../../engine/bindings';
import { byState, inOrder, treeInProgress } from '../../rules/library/library';
import { TreesStore } from '../../state/library/trees.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { ArchivedTrees } from './archived-trees';
import { TreeCard } from './tree-card';
import { TreeRow } from './tree-row';
import { Segments, type Segment } from '../../shared/segments';

const ORDERS: readonly LibraryOrder[] = ['recent', 'state', 'name'];

/** «Seguir escribiendo», then the trees in the order the author chose, or the ones that were put away (Biblioteca, BibliotecaEstado). */
@Component({
  selector: 'vv-library-trees',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ArchivedTrees, KiIcon, KiMenu, KiMenuItem, Segments, TreeCard, TreeRow],
  templateUrl: './trees.html',
  styleUrl: './trees.css',
})
export class LibraryTrees {
  readonly works = input.required<readonly WorkSummary[]>();
  readonly path = input.required<string>();
  readonly locationError = input<string | null>(null);
  readonly opened = output<string>();
  readonly forgotten = output<string>();
  readonly located = output<string>();
  protected readonly trees = inject(TreesStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.library;
  protected readonly orders = ORDERS;
  /** The ones put away last come first. */
  protected readonly away = computed(() => this.works().filter((work) => work.archived).sort((a, b) => (b.archivedOn ?? '').localeCompare(a.archivedOn ?? '')));
  private readonly live = computed(() => this.works().filter((work) => !work.archived));
  /** The tree in progress stands apart only while the last used come first. */
  protected readonly featured = computed(() => (this.trees.order() === 'recent' && !this.trees.archived() ? treeInProgress(this.live(), this.openWork.lastOpened()) : null));
  protected readonly groups = computed(() => byState(this.live()));
  /** By state the trees are rows of their groups, and only one whose folder is lost keeps its card. */
  protected readonly cards = computed(() => {
    const live = this.trees.order() === 'state' ? this.live().filter((work) => work.missing) : this.live().filter((work) => work !== this.featured());
    return inOrder(live, this.trees.order());
  });
  protected readonly shelves = computed((): readonly Segment<'trees' | 'archived'>[] => [
    { value: 'trees', label: this.copy.trees },
    { value: 'archived', label: fill(this.copy.archived, { n: String(this.away().length) }) },
  ]);
  protected readonly orderedBy = computed(() => fill(this.copy.orderedBy, { order: this.copy.orders[this.trees.order()].toLocaleLowerCase('es') }));

  protected arranged(event: CustomEvent<{ value: string }>): void {
    const order = ORDERS.find((candidate) => candidate === event.detail.value);
    if (order) this.trees.arrange(order);
  }
}
