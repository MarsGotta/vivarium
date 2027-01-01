import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { barsOn, type Axis } from '../../../rules/story/season-axis';
import type { SeasonRow } from '../../../rules/story/seasons';

/** The axis with today marked, and a row per root with a bar for each of its dates that fits in it. */
@Component({
  selector: 'vv-month-strip',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './month-strip.html',
  styleUrl: './month-strip.css',
})
export class MonthStrip {
  readonly rows = input.required<readonly SeasonRow[]>();
  readonly axis = input.required<Axis>();
  readonly picked = input<string | null>(null);
  readonly chosen = output<string>();
  protected readonly drawn = computed(() => this.rows().map((row) => ({
    row,
    bars: barsOn(this.axis(), row.seasons),
    said: row.seasons.map((season) => `${season.property}: ${season.written}`).join(' · '),
  })));

  /** The first property is outlined, the second filled soft, and any other takes a thread's colour. */
  protected tone(ink: number): string {
    return ink < 2 ? ['outline', 'soft-fill'][ink]! : `hilo-${(ink % 4) + 1}`;
  }
}
