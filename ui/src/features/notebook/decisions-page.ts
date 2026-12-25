import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { DecisionMark, NotebookEntry, NotebookSection, RetiredPlace } from '../../engine/bindings';
import { type Standing, type WorkPlaces, countStandings, opensInWindow, pendingWhere } from '../../rules/notebook';
import { shortDay } from '../../rules/planned';
import { MarkdownLine } from '../../shared/markdown-line';
import { NotebookStore } from '../../state/notebook.store';
import { WorkStore } from '../../state/work.store';
import { DecisionNew } from './decision-new';
import { NotebookEntryCard } from './notebook-entry';
import { returnFocus } from './return-focus';
import { type PartChoice, gistOf, partsOf, titleOf } from './notebook-rules';

type Filter = 'all' | 'pending' | 'retired';

/** How many decisions the page shows before it offers the older ones. */
const SHOWN = 20;

/** One decision as its row says it. */
interface Row {
  readonly entry: NotebookEntry;
  readonly title: string;
  readonly standing: Standing;
  readonly state: string;
  readonly meta: string;
  readonly said: string;
  readonly still: string | null;
  readonly place: RetiredPlace | null;
}

/**
 * Decisiones (P16): what is decided, newest first, each with where it stands, its day and the parts it touches. A row opens
 * and is edited where it is, with its actions, each of which can be taken back; a new one is written at the top.
 */
@Component({
  selector: 'vv-decisions-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DecisionNew, KiButton, KiIcon, MarkdownLine, NotebookEntryCard],
  templateUrl: './decisions-page.html',
  styleUrl: './notebook-pages.css',
})
export class DecisionsPage {
  readonly section = input.required<NotebookSection>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.notebook.pages;
  protected readonly lead = es.notebook.sections.decision.hint;
  protected readonly heading = es.notebook.sections.decision.name;
  protected readonly filterLabel = es.notebook.filter.label;
  protected readonly listLabel = fill(es.notebook.list, { section: es.notebook.sections.decision.name });
  protected readonly empty = es.notebook.sections.decision.empty;
  protected readonly filter = signal<Filter>('all');
  private readonly older = signal(false);
  /** The row that is open: the first one, until she opens another or closes it. */
  private readonly opened = linkedSignal<string | null, string | null>({ source: () => this.store.selected(), computation: (asked, previous) => asked ?? previous?.value ?? null });
  private readonly closedFirst = signal(false);

  private readonly places = computed<WorkPlaces>(() => ({ nodes: this.work.work()?.nodes ?? [], documents: this.work.work()?.documents ?? [] }));
  private readonly all = computed<Row[]>(() => this.section().entries.map((entry) => this.row(entry)));
  private readonly filtered = computed(() => {
    const filter = this.filter();
    return filter === 'all' ? this.all() : this.all().filter((row) => row.standing === filter);
  });
  protected readonly rows = computed(() => (this.older() ? this.filtered() : this.filtered().slice(0, SHOWN)));
  protected readonly rest = computed(() => {
    const count = this.filtered().length - this.rows().length;
    return count === 0 ? null : count === 1 ? this.copy.olderOne : fill(this.copy.older, { count: String(count) });
  });
  protected readonly openId = computed(() => this.opened() ?? (this.closedFirst() ? null : this.rows()[0]?.entry.id ?? null));
  protected readonly filters = computed(() => {
    const counts = countStandings(this.all().map((row) => row.standing));
    return [
      { filter: 'all' as const, label: fill(this.copy.all, { count: String(counts.all) }) },
      { filter: 'pending' as const, label: fill(this.copy.pending, { count: String(counts.pending) }) },
      { filter: 'retired' as const, label: fill(this.copy.retired, { count: String(counts.retired) }) },
    ];
  });

  private row(entry: NotebookEntry): Row {
    const standing = this.store.standing(entry);
    const places = standing === 'pending' ? this.store.placesOf(entry.id) : [];
    const touched = partsOf(entry, places, this.places());
    const affects = touched ? fill(es.notebook.standing.affects, { parts: touched }) : this.copy.nowhere;
    return {
      entry, standing, title: titleOf(entry), state: es.notebook.standing[standing],
      meta: [entry.date ? shortDay(entry.date) : null, affects].filter(Boolean).join(' · '),
      said: gistOf(entry) ?? (standing === 'decided' && !touched ? this.copy.heeded : ''),
      still: places.length ? fill(this.copy.still, { where: pendingWhere(places, this.places()) }) : null,
      place: places.find((place) => opensInWindow(place, this.places())) ?? places[0] ?? null,
    };
  }

  constructor() {
    returnFocus(this.store.selected);
  }

  protected choose(filter: Filter): void {
    this.filter.set(filter);
  }

  protected showOlder(): void {
    this.older.set(true);
  }

  protected toggle(id: string): void {
    const closing = this.openId() === id;
    this.store.selected.set(null);
    this.closedFirst.set(closing);
    this.opened.set(closing ? null : id);
  }

  protected edit(id: string): void {
    this.opened.set(id);
    this.store.selected.set(id);
  }

  protected written(id: string): void {
    this.filter.set('all');
    this.closedFirst.set(false);
    this.opened.set(id);
  }

  protected mark(entry: NotebookEntry, mark: DecisionMark): void {
    this.opened.set(entry.id);
    void this.store.mark(entry, mark);
  }

  protected goTo(place: RetiredPlace): void {
    if (place.kind === 'root') return void this.work.openMentionRoot(place.id);
    if (place.kind === 'entry') return void this.work.openNotebook(place.id);
    const hit = place.hits[0];
    void (hit === undefined ? this.work.openBranch(place.id) : this.work.openBranchAt(place.id, hit.block, hit.quote));
  }
}
