import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import { KiButton, KiEmptyState } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { LedgerRow, NotebookEntry } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { knowersLine } from '../../rules/connections';
import { WorkStore } from '../../state/work.store';

/**
 * Raíces › Quién sabe qué: who knows each secret and who does not, computed from the Secret roots. There is no second copy:
 * a secret is edited where it lives, and the old notes of the notebook only show here until the author removes them.
 */
@Component({
  selector: 'vv-who-knows',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState],
  templateUrl: './knowledge.html',
  styleUrl: './knowledge.css',
})
export class WorkKnowledge {
  readonly workId = input.required<string>();
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.whoKnows;
  protected readonly view = resource({
    params: () => ({ work: this.workId() }),
    loader: ({ params }) => this.engine.knowledgeView(params.work),
  });
  protected readonly rows = computed(() => (this.view.hasValue() ? this.view.value().rows : []));
  protected readonly notes = computed(() => (this.view.hasValue() ? this.view.value().notes : []));
  /** The notes that retired phrases: the decisions the view links to. */
  protected readonly retired = computed(() => this.notes().filter((note) => note.phrases.length > 0));

  /** Who knows it, compactly («Anya, Grace y Leo, desde siempre»), or that nobody is noted yet: every secret has its row. */
  protected knows(row: LedgerRow): string {
    if (!row.knows.length) return this.copy.unnoted;
    return knowersLine(row.knows, this.copy);
  }

  /** Whether the row says who knows it: when someone does, or when nobody is noted either way. */
  protected saysKnows(row: LedgerRow): boolean {
    return row.knows.length > 0 || row.unaware.length === 0;
  }

  protected unaware(row: LedgerRow): string {
    return row.unaware.join(', ');
  }

  protected open(row: LedgerRow): void {
    void this.work.openMentionRoot(row.id);
  }

  protected openNote(note: NotebookEntry): void {
    void this.work.openNotebook(note.id);
  }

  protected openLabel(row: LedgerRow): string {
    return fill(this.copy.open, { name: row.name });
  }
}
