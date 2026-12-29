import { ChangeDetectionStrategy, Component, computed, inject, input, linkedSignal, resource, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { WhereWeAreView as View } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { publishedType } from '../../../rules/phrases';
import { headingDay, lastCloseLine, unitOf } from '../../../rules/where-we-are';
import { WorkStore } from '../../../state/work.store';
import { WhereCalendar } from './where-calendar';
import { WhereNext } from './where-next';
import { DocNotes } from '../doc-notes';
import { WherePending } from './where-pending';
import { WhereSeason } from './where-season';
import { WhereSince } from './where-since';
import { Wait } from '../../../shared/wait';
import { FoundStore } from '../../../state/found.store';

/**
 * «Dónde estamos» as a view, as DocDonde draws it: the day, what is to be written today, the run of the work and its
 * week, the delivery calendar, what came out and was decided, what is pending and the note of the last session. The
 * engine computes every value on the author's clock; this only names it. What the view does not use of the text sits
 * under the shared «Sin clasificar», where a double click edits a paragraph in place as in every view; the text stays the author's.
 */
@Component({
  selector: 'vv-where-we-are-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, DocNotes, WhereCalendar, WhereNext, WherePending, WhereSeason, WhereSince, Wait],
  templateUrl: './where-we-are-view.html',
  styleUrl: './where-we-are-view.css',
})
export class WhereWeAreView {
  /** The work whose «Dónde estamos» is shown; nothing is read without one. */
  readonly workId = input<string | null>(null);

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  protected readonly found = inject(FoundStore);
  protected readonly copy = es.whereView;
  protected readonly eyebrow = es.documentPage.eyebrow.whereWeAre;
  private readonly tick = signal(0);

  protected readonly data = resource({
    params: () => {
      const id = this.workId();
      // Read again after each save, so that a note edited in place shows as it was saved, with the ids the editor holds.
      return id ? { id, tick: this.tick(), saved: this.work.savedRevision() } : undefined;
    },
    loader: ({ params }) => this.engine.whereWeAreView(params.id),
  });
  /** What was read last stays on screen while it is read again. */
  protected readonly view = linkedSignal<View | undefined, View | null>({
    source: () => (this.data.hasValue() ? this.data.value() : undefined),
    computation: (read, before) => read ?? before?.value ?? null,
  });

  /** What the work publishes, in its kit's words. */
  protected readonly unit = computed(() => unitOf(publishedType(this.work.work()?.types ?? [])));
  protected readonly heading = computed(() => {
    const view = this.view();
    return view ? headingDay(view.today) : '';
  });
  protected readonly lastClose = computed(() => lastCloseLine(this.view()?.lastClose ?? null));
  /** What the kit calls the run of the work («La temporada»), or the work's title when it names none. */
  protected readonly seasonHeading = computed(() => this.view()?.season?.whole ?? this.work.work()?.title ?? '');
  /** Which of the two halves of the lower grid have something to show: one alone takes the whole width. */
  protected readonly halves = computed(() => {
    const view = this.view();
    const since = Boolean(view?.since.items.length);
    const pending = Boolean(view && (view.pending.decisions || view.pending.threads || view.pending.practice || view.note || this.found.early().length));
    return { since, pending, any: since || pending, both: since && pending };
  });

  constructor() {
    this.found.reload();
  }

  protected reload(): void {
    this.tick.update((value) => value + 1);
  }
}
