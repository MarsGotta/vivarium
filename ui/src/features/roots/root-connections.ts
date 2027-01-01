import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { RootMentions } from '../../engine/bindings';
import { chapterStrip, mentionTally, placesLine, type Presence } from '../../rules/roots/connections';
import { type Change, changesOf, knownBy } from '../../rules/roots/root-page';
import { RootPageStore } from '../../state/roots/root-page.store';
import { RootStore } from '../../state/roots/root.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { RailRelations } from './page/rail-relations';
import { RootKept } from './root-kept';

/**
 * The column of connections of a root's page (Raiz): its relations (with whom, their label and how many scenes), what it
 * knows, where it appears and its source. Links to places, objects and secrets show in the card, where the fields name them.
 */
@Component({
  selector: 'vv-root-connections',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [RailRelations, RootKept],
  templateUrl: './root-connections.html',
  styleUrl: './root-connections.css',
})
export class RootConnections {
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  /** The occurrences of the root's name, when they are read already. */
  readonly mentions = input<RootMentions | null>(null);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly page = inject(RootPageStore);
  protected readonly side = es.rootPage.side;
  protected readonly copy = es.roots.connections;
  protected readonly stripLabel = computed(() => (this.openWork.work()?.installments === false ? this.copy.stripLabelTogether : this.copy.stripLabel));

  /** «Cómo cambia»: everything that holds from a branch on, in the order of the work. */
  protected readonly changes = computed<Change[]>(() => changesOf({
    root: this.rootId(),
    properties: this.page.data()?.properties ?? [],
    connections: this.page.connections().flatMap((one) => {
      const name = this.page.catalogue().find((root) => root.id === one.other)?.name;
      return name ? [{ file: one.file, name, labels: one.labels }] : [];
    }),
    knows: this.page.page()?.knows ?? [],
    nodes: this.page.nodes(),
    roots: this.page.catalogue(),
  }));
  /** The sections of the text that keep facts and are no property of the root («Citas guardadas»). */
  protected readonly sections = computed(() => {
    const own = new Set(this.page.rows().map((row) => this.page.headingOf(row.property.name)));
    const kept = this.roots.kept.hasValue() ? this.roots.kept.value() : [];
    return [...new Set(kept.map((fact) => fact.heading).filter((heading) => heading && !own.has(heading)))];
  });

  /** «Sabe»: what it knows or suspects now, and since when. */
  protected readonly knows = computed(() => knownBy(this.rootId(), this.page.page()?.knows ?? [], this.page.nodes(), this.page.catalogue()));

  protected openChange(change: Change): void {
    if (change.property) this.page.select(change.property);
  }

  private readonly nodes = computed(() => this.openWork.work()?.nodes ?? []);
  private readonly branchIds = computed(() => (this.mentions()?.rows ?? []).map((row) => row.branchId));
  protected readonly strip = computed(() => chapterStrip(this.nodes(), new Set(this.branchIds())));
  protected readonly appears = computed(() => {
    const mentions = this.mentions();
    if (!mentions?.rows.length) return null;
    const tally = mentionTally(this.nodes(), this.branchIds(), this.copy.plan);
    const line = fill(tally.count === 1 ? this.copy.appearsOnce : this.copy.appearsIn, { count: String(tally.count), places: placesLine(tally.places, this.copy.and) });
    const last = this.nodes().find((node) => node.label === tally.last || node.short === tally.last)?.code ?? tally.last;
    return last ? `${line} · ${fill(this.copy.last, { label: last })}` : line;
  });
  protected readonly label = computed(() => fill(this.copy.title, { name: this.name() }));

  /** How dark a cell of the strip is: 2 when what it holds is published, 1 for drafts only, 0 for nothing. */
  protected level(state: Presence): number {
    return state === 'published' ? 2 : state === 'draft' ? 1 : 0;
  }

  protected openRoot(event: Event, id: string): void {
    event.preventDefault();
    void this.work.openMentionRoot(id);
  }
}
