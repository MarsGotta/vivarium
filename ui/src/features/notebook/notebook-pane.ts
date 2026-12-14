import { ChangeDetectionStrategy, Component, computed, effect, inject, untracked } from '@angular/core';
import { KiAlert, KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { NotebookSection } from '../../engine/bindings';
import { type DecisionFilter, countStandings } from '../../rules/notebook';
import { NotebookStore } from '../../state/notebook.store';
import { RootStore } from '../../state/root.store';
import { WorkStore } from '../../state/work.store';
import { NotebookSectionView } from './notebook-section';
import { partChoices, sectionName } from './notebook-rules';

/** The filters of the decisions, in the order the canvas draws them. */
const FILTERS: readonly DecisionFilter[] = ['all', 'pending', 'decided', 'retired'];

/**
 * The Cuaderno: the work's working memory. Opened from a row of the lateral it is the page of one section
 * (Decisiones, Revisiones), a calm list with the newest first; opened whole it shows every section of the
 * kit. An entry opens where it is and is edited there.
 */
@Component({
  selector: 'vv-notebook-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton, KiIcon, NotebookSectionView],
  templateUrl: './notebook-pane.html',
  styleUrl: './notebook-pane.css',
})
export class NotebookPane {
  protected readonly store = inject(NotebookStore);
  private readonly roots = inject(RootStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.notebook;
  protected readonly parts = computed(() => partChoices(this.work.work()?.nodes ?? []));
  /** The section the page is about, from the lateral's row; none when the whole Cuaderno is open. */
  protected readonly page = computed<NotebookSection | null>(() => {
    const kind = this.store.section();
    return kind ? this.store.shown()[0] ?? null : null;
  });
  protected readonly title = computed(() => {
    const kind = this.store.section();
    const section = this.page();
    return kind ? (section ? sectionName(section) : sectionName({ kind, label: null })) : this.copy.name;
  });
  protected readonly hint = computed(() => {
    const section = this.page();
    const known = this.copy.sections as Record<string, { hint: string } | undefined>;
    return section ? section.hint ?? known[section.kind]?.hint ?? null : this.copy.intro;
  });
  protected readonly decisions = computed(() => this.page()?.kind === 'decision');
  protected readonly filters = computed(() => {
    const standings = (this.page()?.entries ?? []).map((entry) => this.store.standing(entry));
    const counts = countStandings(standings);
    const names = this.copy.filter;
    return FILTERS.map((filter) => ({ filter, label: `${names[filter]} · ${counts[filter]}` }));
  });

  constructor() {
    // An entry asked for from outside, such as «Ver la decisión» in Comprobar, opens when the pane does.
    effect(() => {
      const asked = this.roots.notebookEntry();
      if (asked) this.store.selected.set(asked);
    });
    // Each page starts with every decision in view.
    effect(() => {
      this.store.section();
      untracked(() => this.store.filter.set('all'));
    });
  }

  protected choose(filter: DecisionFilter): void {
    this.store.filter.set(filter);
  }
}
