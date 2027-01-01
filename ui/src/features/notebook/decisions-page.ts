import { ChangeDetectionStrategy, Component, computed, inject, input, signal, effect, untracked } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { DecisionMark, NotebookEntry, NotebookSection, RetiredPlace } from '../../engine/bindings';
import { type Standing, type WorkPlaces, countStandings, opensInWindow } from '../../rules/notebook/notebook';
import { MarkdownLine } from '../../shared/markdown-line';
import { Side } from '../../shared/side';
import { NoticeColumn } from '../base';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { DecisionNew } from './decision-new';
import { detailChoice } from './detail-choice';
import { NotebookEntryCard } from './notebook-entry';
import { NotebookFailed } from './notebook-failed';
import { returnFocus } from './return-focus';
import { type PartChoice, decisionFace } from '../../rules/notebook/entries';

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
 * Decisiones (P16): what is decided, newest first, each with where it stands, its day and the parts it touches. A press on a
 * row shows it at the right, where it is edited, with its actions, each of which can be taken back; a new one is written at
 * the top.
 */
@Component({
  selector: 'vv-decisions-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DecisionNew, KiButton, MarkdownLine, NoticeColumn, NotebookEntryCard, NotebookFailed, Side],
  host: { '(keydown.escape)': 'choice.close()' },
  templateUrl: './decisions-page.html',
  styleUrls: ['./notebook-pages.css', './notebook-detail.css'],
})
export class DecisionsPage {
  readonly section = input.required<NotebookSection>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.notebook.pages;
  protected readonly lead = es.notebook.sections.decision.hint;
  protected readonly heading = es.notebook.sections.decision.name;
  protected readonly filterLabel = es.notebook.filter.label;
  protected readonly listLabel = fill(es.notebook.list, { section: es.notebook.sections.decision.name });
  protected readonly empty = es.notebook.sections.decision.empty;
  protected readonly filter = signal<Filter>('all');
  private readonly older = signal(false);
  private readonly places = computed<WorkPlaces>(() => ({ nodes: this.openWork.work()?.nodes ?? [], documents: this.openWork.work()?.documents ?? [] }));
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
  protected readonly filters = computed(() => {
    const counts = countStandings(this.all().map((row) => row.standing));
    return [
      { filter: 'all' as const, label: fill(this.copy.all, { count: String(counts.all) }) },
      { filter: 'pending' as const, label: fill(this.copy.pending, { count: String(counts.pending) }) },
      { filter: 'retired' as const, label: fill(this.copy.retired, { count: String(counts.retired) }) },
    ];
  });

  protected readonly choice = detailChoice(computed(() => this.filtered().map((row) => row.entry.id)), computed(() => this.all().map((row) => row.entry.id)), this.store);
  /** The decision shown at the right: one, or none once closed. */
  protected readonly detail = computed(() => this.all().filter((row) => row.entry.id === this.choice.openId()));

  private row(entry: NotebookEntry): Row {
    const standing = this.store.standing(entry);
    const places = standing === 'pending' ? this.store.placesOf(entry.id) : [];
    return {
      entry, standing, state: es.notebook.standing[standing], ...decisionFace(entry, standing, places, this.places()),
      place: places.find((place) => opensInWindow(place, this.places())) ?? places[0] ?? null,
    };
  }

  constructor() {
    returnFocus(this.store.selected);
    effect(() => {
      const asked = this.store.reveal();
      if (asked === null || !this.all().some((row) => row.entry.id === asked)) return;
      untracked(() => {
        this.filter.set('all');
        this.older.set(true);
        this.choice.reveal(asked);
        this.store.askToRead(null);
      });
    });
  }

  protected choose(filter: Filter): void {
    this.filter.set(filter);
    this.choice.show(this.filtered()[0]?.entry.id ?? null);
  }

  protected showOlder(): void {
    this.older.set(true);
  }

  protected written(id: string): void {
    this.filter.set('all');
    this.choice.show(id);
  }

  protected mark(entry: NotebookEntry, mark: DecisionMark): void {
    void this.store.mark(entry, mark);
  }

  protected goTo(place: RetiredPlace): void {
    if (place.kind === 'root') return void this.work.openMentionRoot(place.id);
    if (place.kind === 'entry') return void this.work.openNotebook(place.id);
    const hit = place.hits[0];
    void (hit === undefined ? this.work.openBranch(place.id) : this.work.openBranchAt(place.id, hit.block, hit.quote));
  }
}
