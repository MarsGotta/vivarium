import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { BoardPart } from '../../../engine/bindings';
import { type PartWords, oneOf } from '../../../rules/story/metrics-board';
import { MetricsStore } from '../../../state/story/metrics.store';

/** The parts that could not be read, said above the rest, which stays in sight (MetricasEstados). */
@Component({
  selector: 'vv-metrics-unread',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  template: `
    @for (part of parts(); track part.id) {
      <div class="unread" role="status">
        <ki-icon name="circle-alert" aria-hidden="true" />
        <div>
          <b>{{ said(part) }}</b>
          <p>{{ copy.rest }}</p>
        </div>
        <ki-button variant="secondary" size="sm" (click)="store.metrics.reload()">{{ copy.again }}</ki-button>
      </div>
    }
  `,
  styles: `
    .unread { display: flex; align-items: center; gap: var(--vv-s3); margin-top: 18px; padding: 12px 16px; border: 1px solid var(--vv-line); border-radius: 12px; background: var(--vv-raised); font-size: 13px; line-height: 20px; }
    .unread div { flex: 1; min-width: 0; }
    b { font-weight: 600; }
    p { margin: 0; color: var(--vv-ink-2); }
    ki-icon { width: 20px; height: 20px; color: var(--vv-ink-3); flex: none; }
  `,
})
export class MetricsUnread {
  readonly parts = input.required<readonly BoardPart[]>();
  readonly words = input.required<PartWords>();
  protected readonly store = inject(MetricsStore);
  protected readonly copy = es.board;
  private readonly one = computed(() => oneOf(this.words()).replace(/^./u, (first) => first.toLocaleUpperCase('es')));

  protected said(part: BoardPart): string {
    // A file that will not be read has no number of its own: it is named by what holds it.
    const place = part.place || fill(es.board.unreadIn, { one: this.one(), holder: part.name });
    return fill(es.board.unread, { place });
  }
}
