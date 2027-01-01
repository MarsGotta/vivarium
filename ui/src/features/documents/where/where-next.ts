import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { TodayPart } from '../../../engine/bindings';
import { partLine, prepareLabel, todayHeading, wordsLine } from '../../../rules/documents/where-we-are';
import { PreparationStore } from '../../../state/writing/preparation.store';
import { WorkStore } from '../../../state/writing/work.store';

/** «Hoy toca»: the part to write today, its line, «Seguir escribiendo», «Preparar la parte» and its words against the usual length. */
@Component({
  selector: 'vv-where-next',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    @if (part(); as part) {
      <section class="dw-next" [attr.aria-label]="copy.nextLabel">
        <span class="vv-eyebrow next-eyebrow">{{ copy.next }}</span>
        <h2>{{ heading(part) }}</h2>
        @if (line(part); as line) {
          <p>{{ line }}</p>
        }
        <div class="next-actions">
          <ki-button variant="primary" size="sm" data-action="keep-writing" (click)="keepWriting(part)">{{ copy.keepWriting }}</ki-button>
          <ki-button variant="secondary" size="sm" data-action="prepare" (click)="prepare(part)">{{ prepareLabel(part) }}</ki-button>
          @if (together()) {
            <span class="vv-meta words">{{ reading(part) }}</span>
          } @else if (words(part); as words) {
            <span class="vv-meta words">{{ words }}</span>
          }
        </div>
      </section>
    }
  `,
  styleUrls: ['./where-shared.css', './where-next.css'],
  host: { '[hidden]': '!part()' },
})
export class WhereNext {
  readonly part = input<TodayPart | null>(null);
  /** In a work that comes out together the card says how long the text takes to read. */
  readonly together = input(false);
  protected readonly reading = (part: TodayPart): string => fill(es.listen.readingTime, { minutes: String(part.readingMinutes) });
  private readonly work = inject(WorkStore);
  private readonly preparation = inject(PreparationStore);
  protected readonly copy = es.whereView;
  protected readonly heading = todayHeading;
  protected readonly line = partLine;
  protected readonly words = wordsLine;
  protected readonly prepareLabel = (part: TodayPart): string => prepareLabel(part.level);

  /** «Seguir escribiendo»: the part opens in the editor. */
  protected keepWriting(part: TodayPart): void {
    void this.work.openBranch(part.branchId);
  }

  /** «Preparar la parte»: the part opens with its Preparar card unfolded. */
  protected prepare(part: TodayPart): void {
    this.preparation.unfoldFor.set(part.branchId);
    void this.work.openBranch(part.branchId);
  }
}
