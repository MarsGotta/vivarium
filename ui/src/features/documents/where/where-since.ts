import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { es } from '../../../copy/es';
import type { WhereWeAreView } from '../../../engine/bindings';
import { type FeedLine, type Unit, feedLines, sinceHeading } from '../../../rules/documents/where-we-are';

/** How a line of the week is marked: a full dot for what came out, a ring for what closed, the decision's thread colour for a decision. */
const MARKS = { published: null, decided: 'dec', closed: 'close' } as const;

/** «Desde el miércoles 9»: what came out and what was decided in the week, newest first, one line each with its day. */
@Component({
  selector: 'vv-where-since',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <section class="dw-box" [attr.aria-label]="copy.sinceLabel">
      <h2 class="vv-doc-h2">{{ heading() }} <span class="vv-meta">{{ view().together ? copy.sinceApproved : copy.sinceMeta }}</span></h2>
      <ol class="dw-feed">
        @for (line of lines(); track $index) {
          <li><span class="dw-d">{{ line.date }}</span><span class="dw-b" [attr.data-k]="mark(line)"></span><span><b>{{ line.title }}</b>@if (line.meta) {<span class="m">{{ separator + line.meta }}</span>}
            @if (line.each.length) {
              <ul class="each">
                @for (said of line.each; track $index) {
                  <li>{{ said }}</li>
                }
              </ul>
            }
          </span></li>
        }
      </ol>
    </section>
  `,
  styleUrls: ['./where-shared.css', './where-since.css'],
  host: { '[hidden]': '!lines().length' },
})
export class WhereSince {
  readonly view = input.required<WhereWeAreView>();
  readonly unit = input.required<Unit>();
  protected readonly copy = es.whereView;
  /** The board's space and middle dot before the quiet words of a line. */
  protected readonly separator = ' · ';
  protected readonly heading = computed(() => sinceHeading(this.view().since.from, this.view().today, this.view().together));
  protected readonly lines = computed(() => feedLines(this.view().since.items, this.unit(), this.view().together));

  protected mark(line: FeedLine): string | null {
    return MARKS[line.mark];
  }
}
