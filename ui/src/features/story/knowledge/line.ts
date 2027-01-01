import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import type { Line, Mark } from '../../../rules/story/discoveries-path';
import { DiscoveryMark } from './mark';
import type { Dropped } from './selection';

/** The mark being dragged along a line, shared so that only its own line takes it. */
const dragged = signal<{ secret: string; who: string } | null>(null);

/** One secret along the first level. */
@Component({
  selector: 'vv-discovery-line',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DiscoveryMark],
  templateUrl: './line.html',
  styleUrl: './path.css',
})
export class DiscoveryLine {
  readonly line = input.required<Line>();
  readonly here = input.required<number>();
  readonly count = input.required<number>();
  readonly columns = input.required<readonly number[]>();
  readonly chosen = input(false);
  readonly history = output<string>();
  readonly moment = output<{ secret: string; who: string }>();
  readonly dropped = output<Dropped>();

  /** The middle of a column; the last one, «Sin decidir», has its own width. */
  protected x(column: number): string {
    if (column >= this.count()) return 'calc(100% - 42px)';
    return `calc((100% - 84px) * ${((column + 0.5) / this.count()).toFixed(4)})`;
  }

  protected span([from, to]: readonly [number, number]): { left: string; width: string } {
    return { left: this.x(from), width: `calc(${this.x(to)} - ${this.x(from)})` };
  }

  protected open(event: Event, mark: Mark): void {
    event.stopPropagation();
    if (mark.pending) this.moment.emit({ secret: this.line().secret, who: mark.who });
    else this.history.emit(this.line().secret);
  }

  protected label(mark: Mark): string {
    return `${this.line().name}: ${mark.label}`;
  }

  /** ← and → pass from one circle to the next along the line. */
  protected keys(event: KeyboardEvent): void {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const mark = event.target as HTMLElement;
    const all = [...(mark.parentElement?.querySelectorAll<HTMLElement>('.mark') ?? [])];
    all[all.indexOf(mark) + step]?.focus();
  }

  protected drag(event: DragEvent, mark: Mark): void {
    event.dataTransfer?.setData('text/plain', this.line().name);
    dragged.set({ secret: this.line().secret, who: mark.who });
  }

  protected hover(event: DragEvent): void {
    if (dragged()?.secret === this.line().secret) event.preventDefault();
  }

  protected drop(event: DragEvent, column: number): void {
    event.preventDefault();
    const moved = dragged();
    dragged.set(null);
    if (moved) this.dropped.emit({ ...moved, column, x: event.clientX, y: event.clientY });
  }
}
