import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { BoardColumn, BoardRow, MetricType, MetricsBoard } from '../../../engine/bindings';
import { type PartTarget, type PartWords, type Picked, cellLevel, presentLine, timesLine } from '../../../rules/story/metrics-board';
import type { TipText } from '../../../rules/tip';
import { MetricsStore } from '../../../state/story/metrics.store';
import { PartNotesStore } from '../../../state/notebook/part-notes.store';
import { Opens } from '../../../shared/opens';
import { Tip } from '../../../shared/tip';

/** Rows and columns each arrow moves: the head of the columns is row -1 and the names are column -1. */
const STEPS: Readonly<Record<string, readonly [number, number]>> = {
  ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1],
};

/** One row per root and one column per written part: the darker the square, the more it appears there. */
@Component({
  selector: 'vv-metrics-grid',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Opens, Tip],
  templateUrl: './grid.html',
  styleUrl: './grid.css',
  host: { '(keydown)': 'move($event)' },
})
export class MetricsGrid {
  readonly board = input.required<MetricsBoard>();
  readonly types = input.required<readonly MetricType[]>();
  readonly words = input.required<PartWords>();
  readonly picked = input.required<Picked | null>();
  /** The type the rows are filtered by; all of them when empty. */
  readonly filter = input.required<string>();
  readonly filtering = output<string>();
  readonly picks = output<Picked>();
  readonly openPart = output<PartTarget>();
  readonly openRoot = output<string>();
  private readonly store = inject(MetricsStore);
  private readonly notes = inject(PartNotesStore);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  protected readonly copy = es.board;
  protected readonly level = cellLevel;
  protected readonly chips = computed(() => this.types().filter((kind) => !kind.relation && this.board().rows.some((row) => row.typeId === kind.id)));
  protected readonly rows = computed(() => this.board().rows.filter((row) => !this.filter() || row.typeId === this.filter()));
  protected readonly label = computed(() => fill(this.copy.grid, { noun: this.words().noun }));

  protected pickedPart(column: BoardColumn): boolean {
    const picked = this.picked();
    return !!picked && 'part' in picked && picked.part === column.part.id;
  }

  protected pickedRoot(row: BoardRow): boolean {
    const picked = this.picked();
    return (picked?.kind === 'route' || picked?.kind === 'decide') && picked.root === row.id;
  }

  protected pickedCell(row: BoardRow, column: BoardColumn): boolean {
    const picked = this.picked();
    return (picked?.kind === 'cell' || picked?.kind === 'phrases') && picked.root === row.id && picked.part === column.part.id;
  }

  protected columnTip(at: number): TipText {
    return this.tip(at, presentLine(this.board(), at));
  }

  protected cellTip(row: BoardRow, at: number): TipText {
    return this.tip(at, timesLine(row.name, row.counts[at] ?? 0));
  }

  private tip(at: number, line: string): TipText {
    const column = this.board().columns[at];
    const draft = column && !column.firm ? this.copy.draftMark : '';
    return { title: column?.part.name ?? '', body: this.notes.note(column?.part.id ?? '')?.line ?? '', foot: [line, draft].filter(Boolean).join(' · ') };
  }

  protected cellLabel(row: BoardRow, at: number): string {
    return `${this.board().columns[at]?.part.name ?? ''}: ${timesLine(row.name, row.counts[at] ?? 0)}`;
  }

  protected recounting(column: BoardColumn): boolean {
    return this.store.recounting() === column.part.id;
  }

  protected countingLine(): string | null {
    const column = this.board().columns.find((found) => this.recounting(found));
    return column ? fill(this.copy.counting, { place: column.part.place }) : null;
  }

  /** The arrows move about the grid, as pointing does: the card comes with the focus. */
  protected move(event: KeyboardEvent): void {
    const step = STEPS[event.key];
    const from = (event.target as HTMLElement).closest<HTMLElement>('[data-row]');
    if (!step || !from) return;
    const row = Number(from.dataset['row']) + step[0];
    const column = Number(from.dataset['col']) + step[1];
    const to = this.host.querySelector<HTMLElement>(`[data-row="${row}"][data-col="${column}"]`);
    if (!to) return;
    event.preventDefault();
    to.focus();
  }
}
