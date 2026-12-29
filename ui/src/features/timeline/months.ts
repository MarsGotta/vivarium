import { ChangeDetectionStrategy, Component, computed, effect, inject, input, linkedSignal, output, resource, signal } from '@angular/core';
import { KiIcon, KiMenu, KiMenuItem } from '@kimen/angular';
import { datesCopy } from '../../copy/dates';
import { es, fill } from '../../copy/es';
import { monthsCopy } from '../../copy/months';
import { say } from '../../copy/words';
import type { MentionRow, Timeline } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { byFirstNamed, datedKinds, firstPlace, kindOf, saysMonth, turnsIn, undatedByKind, type Turn } from '../../rules/months-view';
import { axisOf, scalesOf, type Scale } from '../../rules/season-axis';
import type { SeasonRow } from '../../rules/seasons';
import { ViewMemory } from '../../state/view-memory';
import { WorkStore } from '../../state/work.store';
import { TimelineEmpty } from './empty';
import { TimelineMonthDetail } from './month-detail';
import { MonthStrip } from './month-strip';
import { readMonths, type MonthsData } from './months-reads';

/** What the author had chosen when she left. */
interface Left {
  readonly reading: boolean;
  readonly hidden: readonly string[];
  readonly picked: string | null;
  readonly scale: Scale | null;
}

/** LibreCrono: a row per root over the months, filtered by its kind, with what opens or closes this month. */
@Component({
  selector: 'vv-timeline-months',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiMenu, KiMenuItem, MonthStrip, TimelineEmpty, TimelineMonthDetail],
  templateUrl: './months.html',
  styleUrl: './months.css',
})
export class TimelineMonths {
  readonly workId = input.required<string>();
  /** The work's timeline, which is drawn again when a file changes: what the roots say is read again with it. */
  readonly view = input.required<Timeline>();
  readonly openRoot = output<string>();
  readonly openMention = output<MentionRow>();

  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly memory = inject(ViewMemory);
  private readonly left = this.memory.recall<Left>('months');
  protected readonly copy = monthsCopy;
  protected readonly title = es.timeline.title;
  protected readonly reading = signal(this.left?.reading ?? false);
  protected readonly hidden = signal<readonly string[]>(this.left?.hidden ?? []);
  protected readonly picked = signal<string | null>(this.left?.picked ?? null);
  /** The scale she chose; none leaves the one the dates ask for. */
  private readonly chosen = signal<Scale | null>(this.left?.scale ?? null);
  protected readonly scaleWord = es.timeline.scale;
  protected readonly loaded = resource({
    params: () => ({ work: this.workId(), view: this.view() }),
    loader: ({ params }) => readMonths(this.engine, params.work),
  });
  protected readonly data = linkedSignal<MonthsData | null, MonthsData | null>({
    source: () => this.loaded.hasValue() ? this.loaded.value() : null,
    computation: (next, previous) => next ?? previous?.value ?? null,
  });
  private readonly now = resource({ params: () => this.view(), loader: () => this.engine.clockNow() });
  private readonly today = computed(() => {
    const at = new Date((this.now.hasValue() ? this.now.value() : 0) * 1000);
    return { year: at.getFullYear(), month: at.getMonth() + 1, day: at.getDate() };
  });
  protected readonly month = computed(() => this.now.hasValue() ? this.today().month : null);
  private readonly possible = computed(() => scalesOf(this.data()?.seasons.rows ?? []));
  protected readonly scales = computed(() => this.possible().possible);
  protected readonly scale = computed(() => {
    const chosen = this.chosen();
    return chosen && this.scales().includes(chosen) ? chosen : this.possible().opens;
  });
  /** Of every row, so that filtering by kind does not move the axis. */
  protected readonly axis = computed(() => axisOf(this.data()?.seasons.rows ?? [], this.scale(), this.today(), 10));
  protected readonly sub = computed(() => say(this.copy.sub));
  protected readonly failed = computed(() => this.loaded.error() !== undefined);
  protected readonly nothing = computed(() => {
    const seasons = this.data()?.seasons;
    return seasons ? !seasons.rows.length && !seasons.undated.length : false;
  });
  protected readonly kinds = computed(() => datedKinds(this.data()?.seasons.rows ?? [], this.data()?.types ?? []));
  private readonly shown = computed(() => (this.data()?.seasons.rows ?? []).filter((row) => !this.hidden().includes(row.kind)));
  /** Where each root is first named, read only when that order is asked for. */
  private readonly named = resource({
    params: () => this.reading() && this.data() ? { work: this.workId(), rows: this.data()!.seasons.rows } : undefined,
    loader: ({ params }) => this.places(params.work, params.rows),
  });
  protected readonly rows = computed(() => this.reading() && this.named.hasValue() ? byFirstNamed(this.shown(), this.named.value()) : this.shown());
  protected readonly undated = computed(() => undatedByKind(
    (this.data()?.seasons.undated ?? []).filter((root) => !this.hidden().includes(root.kind)), this.data()?.types ?? []));
  protected readonly turns = computed(() => {
    const month = this.month();
    return month === null ? [] : turnsIn(this.shown(), month);
  });
  protected readonly detail = computed(() => {
    const id = this.picked();
    const data = this.data();
    const root = [...(data?.seasons.rows ?? []), ...(data?.seasons.undated ?? [])].find((one) => one.id === id);
    return data && root ? { id: root.id, name: root.name, icon: kindOf(root.kind, data.types).icon, properties: data.properties.get(root.id) ?? [], monthly: data.seasons.rows.some((row) => row.id === root.id && saysMonth(row)) } : null;
  });

  constructor() {
    effect(() => this.memory.keep('months', { reading: this.reading(), hidden: this.hidden(), picked: this.picked(), scale: this.chosen() } satisfies Left));
  }

  private async places(work: string, rows: readonly SeasonRow[]): Promise<ReadonlyMap<string, number>> {
    const tree = (this.work.work()?.nodes ?? []).map((node) => node.id);
    const found = await Promise.all(rows.map(async (row) => {
      const mentions = await this.engine.rootMentions(work, row.id).catch(() => null);
      return [row.id, firstPlace(mentions?.rows ?? [], tree)] as const;
    }));
    return new Map(found.flatMap(([id, place]) => place === null ? [] : [[id, place] as const]));
  }

  /** «Meses» are those of any year; the months of one year say which when both can be shown. */
  protected scaleName(scale: Scale): string {
    if (scale === 'anyYear') return this.copy.months;
    if (scale !== 'months' || !this.scales().includes('anyYear')) return es.timeline.scales[scale];
    const year = this.data()?.seasons.rows.flatMap((row) => row.seasons).find((season) => season.dated)?.dated?.from.year;
    return fill(this.copy.monthsOf, { year: String(year) });
  }

  protected choose(event: Event): void {
    this.chosen.set((event as CustomEvent<{ value: Scale }>).detail.value);
  }

  protected toggle(kind: string): void {
    this.hidden.update((ids) => ids.includes(kind) ? ids.filter((id) => id !== kind) : [...ids, kind]);
  }

  protected counted(count: number, one: string, many: string): string {
    return fill(this.copy.undated, { count: String(count), noun: (count === 1 ? one : many).toLocaleLowerCase('es') });
  }

  protected sentence(turn: Turn): string {
    const month = datesCopy.months[this.month()! - 1]!;
    return fill(this.copy[turn.turn], { month: month.charAt(0).toUpperCase() + month.slice(1), property: turn.property, name: turn.name });
  }
}
