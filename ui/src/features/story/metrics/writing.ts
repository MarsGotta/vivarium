import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, input, output, signal, type OnInit } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { BoardColumn, MetricsBoard, PartWord } from '../../../engine/bindings';
import {
  type PartTarget, type PartWords, aboutPace, barHeight, talkLine, usualShare,
} from '../../../rules/story/metrics-board';
import type { TipText } from '../../../rules/tip';
import { MetricsStore } from '../../../state/story/metrics.store';
import { PartNotesStore } from '../../../state/notebook/part-notes.store';
import { ViewMemory } from '../../../state/shell/view-memory';
import { Tip } from '../../../shared/tip';
import { CrutchWords } from './crutch-words';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { MetricsParts } from './parts';
import { MetricsTabs } from './tabs';
import { MetricsUnread } from './unread';

/** What «La escritura» had chosen when the author left it. */
interface Left {
  readonly part: string | null;
  readonly word: string | null;
  readonly paragraph: number | null;
  readonly every: boolean;
}

/** «La escritura» (MetricasOficio.dc.html): the parts with text and, of the one chosen, its pace, its talk and what repeats. */
@Component({
  selector: 'vv-metrics-writing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CrutchWords, KiButton, MetricsParts, MetricsTabs, MetricsUnread, Tip],
  templateUrl: './writing.html',
  styleUrl: './writing.css',
})
export class MetricsWriting implements OnInit {
  readonly board = input.required<MetricsBoard>();
  readonly crutch = input.required<readonly string[]>();
  readonly words = input.required<PartWords>();
  readonly openPart = output<PartTarget>();
  private readonly store = inject(MetricsStore);
  private readonly notes = inject(PartNotesStore);
  private readonly memory = inject(ViewMemory);
  protected readonly talks = inject(OpenWorkStore).talks;
  protected readonly copy = es.board;
  private readonly chosen = signal<string | null>(null);
  protected readonly word = signal<string | null>(null);
  protected readonly pointed = signal<number | null>(null);
  protected readonly every = signal(false);
  protected readonly failed = signal(false);

  constructor() {
    inject(DestroyRef).onDestroy(() => this.memory.keep('metrics-craft', {
      part: this.chosen(), word: this.word(), paragraph: this.pointed(), every: this.every(),
    } satisfies Left));
  }

  ngOnInit(): void {
    const left = this.memory.recall<Left>('metrics-craft');
    this.chosen.set(left?.part ?? null);
    this.word.set(left?.word ?? null);
    this.pointed.set(left?.paragraph ?? null);
    this.every.set(left?.every ?? false);
  }

  protected readonly column = computed<BoardColumn | null>(() => {
    const columns = this.board().columns;
    return columns.find((found) => found.part.id === this.chosen()) ?? columns.at(-1) ?? null;
  });
  protected readonly title = computed(() => fill(this.copy.writingTitle, { place: this.column()?.part.place ?? '' }));
  protected readonly subtitle = computed(() => this.notes.note(this.column()?.part.id ?? '')?.line ?? '');
  protected readonly count = computed(() => {
    const count = this.column()?.paragraphs.length ?? 0;
    return count === 1 ? this.copy.paragraphOne : fill(this.copy.paragraphs, { count: String(count) });
  });
  protected readonly picked = computed<PartWord | null>(() => this.column()?.words.find((used) => used.word === this.word()) ?? null);
  private readonly stretch = computed(() => this.column()?.level[0] ?? null);
  protected readonly bars = computed(() => {
    const column = this.column();
    if (!column) return [];
    const falls = new Set(this.picked()?.paragraphs ?? []);
    return column.paragraphs.map((paragraph, at) => ({
      at, block: paragraph.block, height: barHeight(paragraph.words), spoken: paragraph.spoken, falls: falls.has(at),
      level: !column.levelKept && column.level.some((run) => at >= run.first && at <= run.last),
      label: fill(this.copy.barLabel, { n: String(at + 1), count: String(paragraph.words) }),
      tip: { title: fill(this.copy.paragraphName, { n: String(at + 1) }), body: paragraph.opening, foot: aboutPace(paragraph.words) } satisfies TipText,
    }));
  });
  protected readonly note = computed(() => {
    const run = this.stretch();
    const column = this.column();
    if (!column || !run) return { kind: 'varied', text: this.copy.varied } as const;
    if (column.levelKept) return { kind: 'kept', text: this.copy.levelKept } as const;
    return { kind: 'level', text: fill(this.copy.level, { first: String(run.first + 1), last: String(run.last + 1) }) } as const;
  });
  /** The paragraphs with a sentence of more than forty words, where the work has no dialogue to measure. */
  protected readonly hard = computed(() => (this.column()?.paragraphs ?? []).flatMap((paragraph, at) => (paragraph.long
    ? [{ block: paragraph.block, name: fill(this.copy.paragraphName, { n: String(at + 1) }), opening: paragraph.opening }]
    : [])));
  protected readonly share = computed(() => fill(this.copy.share, { share: String(this.column()?.spokenShare ?? 0) }));
  protected readonly talk = computed(() => {
    const column = this.column();
    return column ? talkLine(column, usualShare(this.board().columns)) : '';
  });
  protected readonly talkLabel = computed(() => fill(this.copy.talkLabel, { share: String(this.column()?.spokenShare ?? 0) }));
  protected readonly chips = computed(() => (this.column()?.words ?? []).map((used) => ({
    word: used.word, text: fill(this.copy.chip, { word: used.word, count: String(used.count) }),
  })));

  protected choose(column: BoardColumn): void {
    this.chosen.set(column.part.id);
    this.word.set(null);
    this.pointed.set(null);
  }

  protected toggle(word: string): void {
    this.word.update((found) => (found === word ? null : word));
  }

  protected go(block: number | null): void {
    const column = this.column();
    if (column) this.openPart.emit({ id: column.part.id, block, sentence: '' });
  }

  protected goStretch(): void {
    this.go(this.column()?.paragraphs[this.stretch()?.first ?? 0]?.block ?? null);
  }

  protected seeWord(): void {
    this.go(this.column()?.paragraphs[this.picked()?.paragraphs[0] ?? 0]?.block ?? null);
  }

  protected async onPurpose(): Promise<void> {
    const part = this.column()?.part.id;
    if (part) this.failed.set(!await this.store.setAside({ kind: 'level', part, on: true }));
  }

  protected async stopCounting(): Promise<void> {
    const word = this.word();
    if (!word) return;
    const kept = await this.store.setAside({ kind: 'word', word, on: true });
    this.failed.set(!kept);
    if (kept) this.word.set(null);
  }
}
