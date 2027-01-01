import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import type { Mark } from '../../../rules/story/discoveries-path';

/** What stands on a line at one column: who, as circles, or the dot of a guide. */
@Component({
  selector: 'vv-discovery-mark',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    @if (mark().dot; as kind) {<span class="dot" [attr.data-dot]="kind"></span>}
    <span class="circles">
      @for (circle of mark().circles; track circle.id) {
        <span class="vv-ini small" [attr.data-f]="circle.tone === 'done' ? null : circle.tone === 'planned' ? 'ya' : 'sin'">@if (circle.reader) {<ki-icon name="book-open" />} @else {{{ circle.text }}}</span>
      }
      @if (mark().more) {<span class="vv-ini small" data-f="ya">{{ mark().more }}</span>}
    </span>
  `,
  styleUrl: './path.css',
  host: { style: 'display: contents' },
})
export class DiscoveryMark {
  readonly mark = input.required<Mark>();
}
