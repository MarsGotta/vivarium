import { ChangeDetectionStrategy, Component, computed, effect, ElementRef, inject, input, linkedSignal, output, signal, untracked } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { Delivery, DeliveryMove } from '../../../engine/bindings';
import { monthGrid, openingMonth, shiftMonth } from '../../../rules/publishing/calendar';
import {
  byDay, dayNear, dayOfPart, dayShort, dayTitle, moveTo, orderWords, overtaken, partsOn, sentence, standingWord, together, undatedParts, type Kind, type OrderQuestion,
} from '../../../rules/publishing/deliveries';
import { publishedType } from '../../../rules/phrases';
import { Side } from '../../../shared/side';
import { Wait } from '../../../shared/wait';
import { escapedFromNowhere } from '../../../shared/escape';
import { ApprovalStore } from '../../../state/publishing/approval.store';
import { DeliveriesStore } from '../../../state/publishing/deliveries.store';
import { PartNotesStore } from '../../../state/notebook/part-notes.store';
import { ViewMemory } from '../../../state/shell/view-memory';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { NoticeColumn } from '../../base';
import { DeliveryAside } from './delivery-aside';
import { DeliveryDetail, type DetailAct } from './delivery-detail';
import { DeliveryMonth } from './delivery-month';
import { DeliveryQuestion } from './delivery-question';
import { Segments, type Segment } from '../../../shared/segments';

/** What is chosen: a part, or a day of the month. */
type Chosen = { readonly part: string } | { readonly day: string };

/** What Entregas had chosen when the author left it. */
interface Left {
  readonly view: 'month' | 'list';
  readonly month: string | null;
  readonly chosen: Chosen | null;
}


/**
 * Entregas (P16): the published, approved and planned parts of the work, by month or as a list. One press opens a part's
 * detail at the right without leaving; only «Abrir la parte», a double click and ⌘↵ go to it. A day is moved by dragging,
 * by «Cambiar» and a press on the new day, or by writing it, and every change can be taken back. A day that passes changes
 * nothing.
 */
@Component({
  selector: 'vv-calendar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DeliveryAside, DeliveryDetail, DeliveryMonth, DeliveryQuestion, KiButton, KiIcon, KiIconButton, NoticeColumn, Segments, Side, Wait],
  providers: [DeliveriesStore, PartNotesStore],
  templateUrl: './calendar.html',
  styleUrl: './calendar.css',
  host: { '(keydown.escape)': 'escape()', '(document:keydown.escape)': 'adrift($event)' },
})
export class WorkCalendar {
  /** The work whose calendar is shown; none while the view is closed, and nothing is read then. */
  readonly workId = input<string | null>(null);
  readonly openPart = output<string>();
  /** «Ver qué cambió»: the part, with its versions beside it. */
  readonly openChanges = output<string>();
  /** A part that another model reads before it is approved: its reading is shown in the part. */
  readonly approve = output<string>();

  protected readonly store = inject(DeliveriesStore);
  protected readonly today = this.store.today;
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly asking = signal(false);
  private readonly openWork = inject(OpenWorkStore);
  private readonly approval = inject(ApprovalStore);
  private readonly notes = inject(PartNotesStore);
  private readonly memory = inject(ViewMemory);

  protected readonly copy = es.calendar;
  protected readonly views: readonly Segment<'month' | 'list'>[] = [{ value: 'month', label: es.calendar.month }, { value: 'list', label: es.calendar.list }];
  private readonly left = linkedSignal<string | null, Left | null>({
    source: () => this.workId(),
    computation: (work) => (work ? untracked(() => this.memory.recall<Left>('calendar')) : null),
  });
  protected readonly view = linkedSignal<'month' | 'list'>(() => this.left()?.view ?? 'month');
  protected readonly chosen = linkedSignal<Chosen | null>(() => this.left()?.chosen ?? null);
  private readonly monthChosen = linkedSignal<string | null>(() => this.left()?.month ?? null);
  protected readonly moving = linkedSignal<Chosen | null, boolean>({ source: () => this.chosen(), computation: () => false });
  protected readonly question = linkedSignal<Chosen | null, OrderQuestion | null>({ source: () => this.chosen(), computation: () => null });

  constructor() {
    effect(() => {
      const work = this.workId();
      untracked(() => this.store.workId.set(work));
    });
  }

  /** What the work publishes, in the words of its kit. */
  private readonly kind = computed<Kind>(() => {
    const type = publishedType(this.openWork.work()?.types ?? []);
    return { noun: type?.noun ?? 'rama', plural: type?.plural ?? 'ramas', gender: type?.gender ?? 'feminine' };
  });
  protected readonly gender = computed(() => this.kind().gender);
  protected readonly openLabel = computed(() => fill(this.copy.open, { the: this.copy.the[this.gender()], noun: this.kind().noun }));
  /** The sentences that name what the work publishes. */
  protected readonly named = computed(() => {
    const { noun, plural, gender } = this.kind();
    const words = { one: this.copy.one[gender], noun, plural };
    return { how: fill(this.copy.howBody, words), freeMonth: fill(this.copy.freeMonthBody, words), allDated: fill(this.copy.allDatedBody, words) };
  });
  protected readonly parts = computed(() => this.store.parts() ?? []);
  protected readonly line = computed(() => sentence(this.parts(), this.today(), this.kind()));
  protected readonly legend = computed(() => [
    { fill: 'pub', word: this.copy.legendPublished[this.gender()] },
    { fill: 'apr', word: this.copy.legendApproved[this.gender()] },
    { fill: 'prev', word: this.copy.legendPlanned[this.gender()] },
  ]);
  private readonly monthKey = computed(() => {
    const dated = this.parts().map((part) => ({ date: dayOfPart(part) })).filter((part) => part.date !== null);
    return this.monthChosen() ?? openingMonth(dated, this.today());
  });
  protected readonly month = computed(() => monthGrid(this.monthKey(), []));
  protected readonly monthTitle = computed(() => this.month().label.replace(/^./, (first) => first.toLocaleUpperCase('es')));
  protected readonly freeMonth = computed(() => !this.parts().some((part) => dayOfPart(part)?.startsWith(this.monthKey())));
  protected readonly undated = computed(() => undatedParts(this.parts()));
  protected readonly nothingLeft = computed(() => !this.parts().some((part) => part.status !== 'published'));
  protected readonly outline = computed(() => this.openWork.work()?.documents.find((document) => document.kind === 'outline')?.id ?? null);
  protected readonly taken = computed(() => new Set(this.parts().flatMap((part) => dayOfPart(part) ?? [])));
  protected readonly rows = computed(() => byDay(this.parts()).map((part) => ({
    part, day: dayOfPart(part), when: dayOfPart(part) ? dayShort(part.date ?? '') : this.copy.noDate,
    summary: this.summary(part), state: standingWord(part, this.gender()),
  })));
  protected readonly part = computed(() => {
    const chosen = this.chosen();
    return chosen && 'part' in chosen ? this.parts().find((part) => part.branchId === chosen.part) ?? null : null;
  });
  protected readonly partOver = computed(() => {
    const part = this.part();
    if (!part) return '';
    const state = standingWord(part, this.gender());
    return part.written ? fill(this.copy.minutes, { state, minutes: String(part.minutes) }) : state;
  });
  protected readonly day = computed(() => {
    const chosen = this.chosen();
    if (!chosen || !('day' in chosen)) return null;
    const on = partsOn(this.parts(), chosen.day);
    const today = this.today();
    const over = chosen.day === today ? this.copy.dayToday : chosen.day < today ? this.copy.dayPast : this.copy.dayLoose;
    return {
      date: chosen.day, title: dayTitle(chosen.day), over, parts: on, open: chosen.day >= today,
      line: on.length ? fill(this.copy.onThatDay, { names: on.map((part) => part.short).join(', ') }) : this.copy.nothingThatDay,
    };
  });
  protected readonly ask = computed(() => {
    const question = this.question();
    return question && orderWords(question, this.today(), this.gender());
  });

  protected readonly copying = (): Promise<string | null> => this.store.copy(this.part()?.branchId ?? '');

  protected readonly summaries = computed(() => new Map(this.parts().map((part) => [part.branchId, this.notes.note(part.branchId)?.line ?? ''] as const)));

  protected summary(part: Delivery): string {
    return this.notes.note(part.branchId)?.line ?? '';
  }

  protected move(delta: number): void {
    this.monthChosen.set(shiftMonth(this.monthKey(), delta));
  }

  protected toToday(): void {
    this.monthChosen.set(this.today().slice(0, 7));
  }

  protected close(): void {
    this.chosen.set(null);
  }

  protected adrift(event: Event): void {
    if (escapedFromNowhere(event, this.element)) this.escape();
  }

  protected escape(): void {
    if (this.question()) this.question.set(null);
    else if (this.moving()) this.moving.set(false);
    else this.close();
  }

  protected pick(part: Delivery): void {
    this.chosen.set({ part: part.branchId });
  }

  /** A press on a day: while moving, the part goes there; otherwise the day's own detail opens. */
  protected pickDay(date: string): void {
    const part = this.part();
    if (part && this.moving()) {
      if (date >= this.today()) void this.moveDay(part, date);
      return;
    }
    this.chosen.set({ day: date });
  }

  protected drop(partId: string, date: string): void {
    const part = this.parts().find((candidate) => candidate.branchId === partId);
    if (!part) return;
    this.pick(part);
    void this.moveDay(part, date);
  }

  private async moveDay(part: Delivery, to: string): Promise<void> {
    this.moving.set(false);
    if (dayOfPart(part) === to) return;
    const behind = overtaken(this.parts(), part, to);
    if (behind.length) {
      this.question.set({ part, to, behind });
      return;
    }
    await this.write(part, to, [moveTo(part.branchId, to)]);
  }

  protected async answer(all: boolean): Promise<void> {
    const question = this.question();
    if (!question) return;
    this.question.set(null);
    const { part, to, behind } = question;
    await this.write(part, to, all ? together(part, behind, to) : [moveTo(part.branchId, to)]);
  }

  private async write(part: Delivery, to: string | null, moves: DeliveryMove[]): Promise<void> {
    const name = part.short;
    const done = to ? fill(this.copy.moved, { name, day: dayNear(to, this.today()) }) : this.copy.dropped;
    const held = dayOfPart(part);
    const stays = held ? fill(this.copy.stays, { name, day: dayNear(held, this.today()) }) : fill(this.copy.staysUndated, { name });
    await this.store.change(moves, done, stays);
  }

  protected act(part: Delivery, act: DetailAct): void {
    switch (act.kind) {
      case 'moving':
        this.moving.set(act.on);
        if (act.on) this.view.set('month');
        break;
      case 'day':
        if (act.day) void this.moveDay(part, act.day);
        else void this.write(part, null, [moveTo(part.branchId, null)]);
        break;
      case 'open':
        this.go(part.branchId);
        break;
      case 'changes':
        this.leave();
        this.openChanges.emit(part.branchId);
        break;
      default:
        void this.settle(part, act);
    }
  }

  private async settle(part: Delivery, act: Extract<DetailAct, { kind: 'approve' | 'publish' }>): Promise<void> {
    if (act.kind === 'approve' && (await this.readsFirst(part.branchId))) {
      this.leave();
      this.approve.emit(part.branchId);
      return;
    }
    const male = this.gender() === 'masculine';
    const words = act.kind === 'approve'
      ? (male ? this.copy.approvedToastMasculine : this.copy.approvedToast)
      : (male ? this.copy.publishedToastMasculine : this.copy.publishedToast);
    // With no day chosen it came out today, which may not be the day the card was opened on.
    const change = act.kind === 'approve'
      ? { kind: 'approve' as const }
      : { kind: 'publish' as const, day: act.day ?? await this.store.readDay(), link: act.link };
    await this.store.change([{ branchId: part.branchId, change }], fill(words, { name: part.short }), fill(this.copy.staysSame, { name: part.short }));
  }

  /** Whether another model reads the part before it is approved: asking takes a moment, and the button waits. */
  private async readsFirst(branchId: string): Promise<boolean> {
    const workId = this.workId();
    if (!workId) return false;
    this.asking.set(true);
    try {
      return await this.approval.readsFirst({ workId, branchId });
    } finally {
      this.asking.set(false);
    }
  }

  /** «Poner aquí»: a part with no day takes the day whose detail is open. */
  protected put(part: Delivery, day: string): void {
    void this.write(part, day, [moveTo(part.branchId, day)]);
  }

  /** Going to the part leaves what was chosen here, so that coming back finds it. */
  protected go(id: string): void {
    this.leave();
    this.openPart.emit(id);
  }

  private leave(): void {
    this.memory.keep('calendar', { view: this.view(), month: this.monthKey(), chosen: this.chosen() } satisfies Left);
  }
}
