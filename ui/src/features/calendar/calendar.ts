import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource, signal } from '@angular/core';
import { KiButton, KiEmptyState, KiIcon, KiIconButton, KiTooltip } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { BranchStatus, CalendarEntry } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { dayOf, monthGrid, openingMonth, shiftMonth, splitEntries, weekdayHeads } from '../../rules/calendar';
import { publishedType } from '../../rules/phrases';
import { WorkStore } from '../../state/work.store';
import { CalendarUndated } from './calendar-undated';

/** How an entry is drawn: what is out, what the author approved, what is approved with its day, and what is only planned for a day. */
type Shown = 'published' | 'approved' | 'scheduled' | 'planned';

/**
 * Entregas, a month at a time as Entregas.dc.html draws it: the published, approved, scheduled and planned parts of the work
 * on the days their own front matter gives them. It only shows: nothing counts, nothing warns, and a day that
 * passes looks like any other. The month opens where today is, and the author moves between months.
 */
@Component({
  selector: 'vv-calendar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CalendarUndated, KiButton, KiEmptyState, KiIcon, KiIconButton, KiTooltip],
  templateUrl: './calendar.html',
  styleUrl: './calendar.css',
})
export class WorkCalendar {
  /** The work whose calendar is shown; none while the view is closed, and nothing is read then. */
  readonly workId = input<string | null>(null);
  readonly openPart = output<string>();

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);

  protected readonly copy = es.calendar;
  protected readonly stateCopy = es.state;
  /** What the work publishes, in the words of its kit: «partes» for a serial, «poemas» for a collection. */
  private readonly published = computed(() => publishedType(this.work.work()?.types ?? []));
  private readonly gender = computed(() => this.published()?.gender ?? 'feminine');
  protected readonly note = computed(() => fill(this.copy.note, { noun: this.published()?.noun ?? 'rama' }));
  /** The four states, each with its fill; the two the author may not know carry a «?» with what they are. */
  protected readonly legend = computed(() => [
    { shown: 'published' as const, word: agree(es.badge.published, this.gender()), help: null },
    { shown: 'approved' as const, word: agree(es.state.badgeApproved, this.gender()), help: { tip: es.state.helpTip, label: es.state.help } },
    { shown: 'scheduled' as const, word: agree(es.state.badgeScheduled, this.gender()), help: { tip: es.state.helpTipScheduled, label: es.state.helpScheduled } },
    { shown: 'planned' as const, word: agree(this.copy.planned, this.gender()), help: null },
  ]);
  protected readonly emptyHeading = computed(() => {
    const states = this.copy.emptyStates;
    const gender = this.gender();
    return fill(this.copy.empty, { plural: this.published()?.plural ?? 'ramas', approved: agree(states.approved, gender), scheduled: agree(states.scheduled, gender), published: agree(states.published, gender) });
  });
  protected readonly emptyBody = computed(() => {
    const kind = this.published();
    return fill(this.copy.emptyBody, { article: agree(this.copy.emptyArticle, kind?.gender ?? 'feminine'), noun: kind?.noun ?? 'rama' });
  });
  protected readonly heads = weekdayHeads();
  /** Today in the author's own clock: the one day the grid marks. */
  protected readonly today = dayOf(new Date());
  protected readonly calendar = resource({
    params: () => this.workId() ?? undefined,
    loader: ({ params }) => this.engine.workCalendar(params),
  });
  private readonly entries = computed(() => (this.calendar.hasValue() ? splitEntries(this.calendar.value().entries) : null));
  /** The month the author moved to; until they move, the one the calendar opens at. */
  private readonly chosen = signal<string | null>(null);
  protected readonly month = computed(() => {
    const entries = this.entries();
    if (!entries) return null;
    return monthGrid(this.chosen() ?? openingMonth(entries.dated, this.today), entries.dated);
  });
  protected readonly undated = computed(() => this.entries()?.undated ?? []);
  protected readonly empty = computed(() => this.calendar.hasValue() && this.calendar.value().entries.length === 0);

  /** «Mes anterior» and «Mes siguiente»: a month at a time, as far as the author wants to go. */
  protected move(delta: number): void {
    const now = this.month();
    if (now) this.chosen.set(shiftMonth(now.key, delta));
  }

  protected readonly shownOf = (entry: CalendarEntry): string => this.shown(entry.status);
  protected readonly stateOf = (entry: CalendarEntry): string => this.state(entry);
  protected readonly nameOf = (entry: CalendarEntry): string => this.name(entry);

  protected shown(status: BranchStatus): Shown {
    return status === 'draft' ? 'planned' : status;
  }

  /** The state in words, kept for whoever cannot tell the fills apart: «Programada» is an approved part with its day. */
  protected state(entry: CalendarEntry): string {
    const gender = this.work.work()?.nodes.find((node) => node.id === entry.branchId)?.level.gender ?? 'feminine';
    return stateWord(entry.status, gender);
  }

  protected name(entry: CalendarEntry): string {
    return fill(this.copy.open, { label: entry.label });
  }
}

function stateWord(status: BranchStatus, gender: 'masculine' | 'feminine'): string {
  if (status === 'draft') return agree(es.calendar.planned, gender);
  const word = status === 'approved' ? es.state.badgeApproved
    : status === 'scheduled' ? es.state.badgeScheduled
      : es.badge.published;
  return agree(word, gender);
}
