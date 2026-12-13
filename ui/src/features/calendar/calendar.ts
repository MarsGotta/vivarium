import { ChangeDetectionStrategy, Component, computed, inject, input, output, resource } from '@angular/core';
import { KiButton, KiEmptyState } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { BranchStatus, CalendarEntry } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { calendarLayout, weekdayHeads } from '../../rules/calendar';
import { publishedType } from '../../rules/phrases';
import { WorkStore } from '../../state/work.store';

/**
 * Calendario: the approved, scheduled and published parts of the work on the days their own front matter
 * gives them. It only shows: nothing counts, nothing warns, and a day that passes looks like any other.
 */
@Component({
  selector: 'vv-calendar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiEmptyState],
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
  /** What the work publishes, in the words of its kit: «partes» for a serial, «poemas» for a collection. */
  private readonly published = computed(() => publishedType(this.work.work()?.types ?? []));
  protected readonly note = computed(() => fill(this.copy.note, { noun: this.published()?.noun ?? 'rama' }));
  protected readonly emptyHeading = computed(() => {
    const gender = this.published()?.gender ?? 'feminine';
    const states = this.copy.emptyStates;
    return fill(this.copy.empty, { plural: this.published()?.plural ?? 'ramas', approved: agree(states.approved, gender), scheduled: agree(states.scheduled, gender), published: agree(states.published, gender) });
  });
  protected readonly emptyBody = computed(() => {
    const kind = this.published();
    return fill(this.copy.emptyBody, { article: agree(this.copy.emptyArticle, kind?.gender ?? 'feminine'), noun: kind?.noun ?? 'rama' });
  });
  protected readonly heads = weekdayHeads();
  protected readonly calendar = resource({
    params: () => this.workId() ?? undefined,
    loader: ({ params }) => this.engine.workCalendar(params),
  });
  protected readonly layout = computed(() => (this.calendar.hasValue() ? calendarLayout(this.calendar.value().entries) : null));
  protected readonly empty = computed(() => this.calendar.hasValue() && this.calendar.value().entries.length === 0);

  /** The kit's noun gives the state its gender: «Aprobada», «Programada», «Publicada». */
  protected state(entry: CalendarEntry): string {
    const gender = this.work.work()?.nodes.find((node) => node.id === entry.branchId)?.level.gender ?? 'feminine';
    return stateWord(entry.status, gender);
  }

  protected name(entry: CalendarEntry): string {
    return fill(this.copy.open, { label: entry.label });
  }
}

function stateWord(status: BranchStatus, gender: 'masculine' | 'feminine'): string {
  if (status === 'draft') return es.badge.draft;
  const word = status === 'approved' ? es.state.badgeApproved
    : status === 'scheduled' ? es.state.badgeScheduled
      : es.badge.published;
  return agree(word, gender);
}
