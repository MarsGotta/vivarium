import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { quotedParts } from '../rules/labels';

/**
 * A row's label on one line, cut once, at its end, with «…» when the row is short (PropLateral), and never leaving a
 * quotation open: what follows the quotation goes first, then the quoted words give way and the guillemet closes after
 * the ellipsis (T9: «Anya tachó «Te echo de…»», never «Anya tach…«Te echo de …»»). What comes before it stays whole.
 */
@Component({
  selector: 'vv-fit-label',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (parts(); as part) {
      <span class="lead">{{ part.before }}</span><span class="mark">«</span><span class="quoted">{{ part.quoted }}</span><span class="mark">»</span><span class="tail">{{ part.after }}</span>
    } @else {
      <span class="whole">{{ text() }}</span>
    }
  `,
  styles: `
    :host { display: inline-flex; min-width: 0; max-width: 100%; overflow: hidden; white-space: nowrap; }
    span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: pre; }
    .whole { flex: 0 1 auto; }
    .lead, .mark { flex: none; }
    .quoted { flex: 0 1000 auto; }
    .tail { flex: 0 1000000 auto; }
  `,
})
export class FitLabel {
  readonly text = input.required<string>();
  protected readonly parts = computed(() => quotedParts(this.text()));
}
