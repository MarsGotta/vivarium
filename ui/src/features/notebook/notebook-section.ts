import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiBadge, KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NotebookSection } from '../../engine/bindings';
import { NotebookStore } from '../../state/notebook.store';
import { NotebookEntryCard } from './notebook-entry';
import { NotebookLedger } from './notebook-ledger';
import { NotebookNewEntry } from './notebook-new-entry';
import { type PartChoice, sectionName } from './notebook-rules';

/** One kind of entry: its name and count, «Nueva entrada», and its entries newest first. */
@Component({
  selector: 'vv-notebook-section',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiIcon, NotebookEntryCard, NotebookLedger, NotebookNewEntry],
  templateUrl: './notebook-section.html',
  styleUrl: './notebook-section.css',
})
export class NotebookSectionView {
  readonly section = input.required<NotebookSection>();
  readonly parts = input.required<readonly PartChoice[]>();
  /** Whether the section is the page itself: its name and hint are the page's, and «Nueva entrada» is the bar's. */
  readonly page = input(false);
  protected readonly store = inject(NotebookStore);
  protected readonly copy = es.notebook;
  private readonly known = this.copy.sections as Record<string, { name: string; hint: string; empty: string } | undefined>;

  protected readonly name = computed(() => sectionName(this.section()));
  protected readonly hint = computed(() => this.section().hint ?? this.known[this.section().kind]?.hint ?? null);
  protected readonly empty = computed(() => this.known[this.section().kind]?.empty ?? this.copy.emptyKit);
  protected readonly listLabel = computed(() => fill(this.copy.list, { section: this.name() }));
  protected readonly count = computed(() => {
    const total = this.section().entries.length;
    return total === 1 ? this.copy.count.one : fill(this.copy.count.many, { count: String(total) });
  });
  /**
   * The entries in view: the filter of the decisions narrows a page of decisions, and nothing else. On that page what
   * waits for the text comes first (PropCuaderno), each group newest first as the engine gave it.
   */
  protected readonly entries = computed(() => {
    const section = this.section();
    const filter = this.store.filter();
    if (!this.page() || section.kind !== 'decision') return section.entries;
    if (filter !== 'all') return section.entries.filter((entry) => this.store.standing(entry) === filter);
    const pending = section.entries.filter((entry) => this.store.standing(entry) === 'pending');
    return [...pending, ...section.entries.filter((entry) => !pending.includes(entry))];
  });
  protected readonly showEmpty = computed(
    () => !this.section().entries.length && !this.section().ledger.length && this.store.creating() !== this.section().kind,
  );
  protected readonly noneInFilter = computed(() => this.section().entries.length > 0 && this.entries().length === 0);
}
