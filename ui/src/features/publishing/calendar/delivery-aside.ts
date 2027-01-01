import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { Delivery } from '../../../engine/bindings';
import { Side } from '../../../shared/side';

/** The day of the month whose detail is open. */
export interface HeldDay {
  readonly date: string;
  readonly title: string;
  readonly over: string;
  readonly line: string;
  readonly parts: readonly Delivery[];
  /** Whether a part can still be put on it. */
  readonly open: boolean;
}

/** What Entregas says at the right while no part is chosen: the day pressed, or how it works and what waits for a date. */
@Component({
  selector: 'vv-delivery-aside',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, Side],
  templateUrl: './delivery-aside.html',
  styleUrl: './delivery-aside.css',
})
export class DeliveryAside {
  readonly day = input<HeldDay | null>(null);
  readonly undated = input.required<readonly Delivery[]>();
  readonly summaries = input.required<ReadonlyMap<string, string>>();
  readonly nothingLeft = input(false);
  readonly outline = input<string | null>(null);
  readonly howBody = input.required<string>();
  readonly allDatedBody = input.required<string>();
  readonly closed = output<void>();
  readonly picked = output<Delivery>();
  readonly put = output<{ part: Delivery; day: string }>();
  readonly went = output<string>();
  protected readonly copy = es.calendar;
}
