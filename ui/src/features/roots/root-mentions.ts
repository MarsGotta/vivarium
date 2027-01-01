import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { MentionRow, RootMentions as Report } from '../../engine/bindings';
import { mentionTally, placesLine } from '../../rules/roots/connections';
import { CommentsStore } from '../../state/review/comments.store';
import { RootCatalogueStore } from '../../state/roots/root-catalogue.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { Wait } from '../../shared/wait';
import { showHealth } from '../../shared/health-popover';

@Component({
  selector: 'vv-root-mentions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, Wait],
  templateUrl: './root-mentions.html',
  styleUrl: './root-mentions.css',
})
export class RootMentions {
  private readonly comments = inject(CommentsStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly rootList = inject(RootCatalogueStore);
  protected readonly copy = es.mentions;
  protected readonly add = es.roots.addAlias;
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  readonly aliasEditable = input(false);
  readonly data = input.required<Report | null>();
  readonly loading = input(false);
  readonly renamed = input(false);
  readonly addAlias = output<void>();

  /** The alias of this root that waits for a decision in Salud, when there is one: it is why nothing is found by name. */
  protected readonly onHold = computed(() => {
    const found = (this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value().roots : []).find((root) => root.id === this.rootId());
    const alias = found?.uncountedAliases[0];
    return alias ? fill(this.copy.onHold, { alias }) : null;
  });
  protected readonly empty = computed(() => this.onHold() ?? fill(this.copy.empty, { name: this.name() }));

  /** Opens the status bar's Salud, where the alias is decided. */
  protected openHealth(): void {
    showHealth();
  }
  /** One row for each sentence: a sentence that names the root twice is shown once (fix pass S47). */
  protected readonly rows = computed(() => {
    const seen = new Set<string>();
    return (this.data()?.rows ?? []).filter((row) => {
      const key = `${row.branchId}\u0000${row.paragraph}\u0000${row.sentence}`;
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    });
  });
  private readonly shortOf = computed(() => new Map((this.openWork.work()?.nodes ?? []).map((node) => [node.id, node.code] as const)));
  protected readonly summary = computed(() => {
    const data = this.data();
    if (!data) return '';
    if (this.renamed()) return this.renamedSummary(data);
    // The same tally the column of connections says, over the same chapters: one count for the whole page.
    const tally = mentionTally(this.openWork.work()?.nodes ?? [], data.rows.map((row) => row.branchId), es.roots.connections.plan);
    return fill(tally.places.length ? this.copy.summary : this.copy.ungrouped, {
      count: String(tally.count),
      places: placesLine(tally.places, es.roots.connections.and),
    });
  });

  private renamedSummary(data: Report): string {
    const occurrences = new Map<string, number>();
    let current = 0;
    for (const row of data.rows) {
      if (row.formerName === null) current += 1;
      else occurrences.set(row.formerName, (occurrences.get(row.formerName) ?? 0) + 1);
    }
    const names = [fill(es.roots.currentMentions, { count: String(current), name: this.name() })];
    for (const [name, count] of occurrences) {
      names.push(fill(es.roots.formerPending, { count: String(count), name }));
    }
    return names.join(', ');
  }

  /** Where a mention is, in short («18 · Aida (III)», «Víspera · Miranda»), so the place never wraps. */
  protected where(row: MentionRow): string {
    return this.shortOf().get(row.branchId) ?? row.location;
  }

  protected open(event: Event, row: MentionRow): void {
    event.preventDefault();
    if (row.formerName) void this.comments.openFormerMention(row, this.rootId());
    else void this.work.openMentionBranch(row);
  }
}
