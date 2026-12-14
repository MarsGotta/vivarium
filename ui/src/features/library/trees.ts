import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { treeInProgress } from '../../rules/library';
import { MigrationStore } from '../../state/migration.store';
import { WorkStore } from '../../state/work.store';
import { TreeCard } from './tree-card';

/** «Seguir escribiendo» and «Tus árboles»: the tree in progress as one large card, and the others in a grid (PropBiblioteca). */
@Component({
  selector: 'vv-library-trees',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiIconButton, KiTooltip, TreeCard],
  templateUrl: './trees.html',
  styleUrl: './trees.css',
  host: { class: 'trees-block' },
})
export class LibraryTrees {
  readonly works = input.required<readonly WorkSummary[]>();
  readonly path = input.required<string>();
  readonly locationError = input<string | null>(null);
  readonly opened = output<string>();
  readonly forgotten = output<string>();
  readonly located = output<string>();
  protected readonly migration = inject(MigrationStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.library;
  protected readonly help = es.treeHelp;
  /** The tree in progress: the one the author was last in. */
  protected readonly featured = computed(() => treeInProgress(this.works(), this.work.lastOpened()));
  protected readonly others = computed(() => this.works().filter((work) => work !== this.featured()));
}
