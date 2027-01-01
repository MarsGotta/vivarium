import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { Segments, type Segment } from '../../../shared/segments';

/** Two ways, one of them pressed, with the line that says what it does. */
@Component({
  selector: 'vv-choice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Segments],
  template: `
    <vv-segments class="ways" fit [segments]="options()" [value]="value()" [label]="label()" (chosen)="pick($event)" />
    @if (note()) { <p class="vv-meta">{{ note() }}</p> }
  `,
  styles: `
    :host { display: block; }
    .ways { display: inline-block; --vv-seg-track: var(--vv-sunk-2); --vv-seg-radius: 9px; --vv-seg-item-radius: 7px; --vv-seg-height: 28px; --vv-seg-cursor: pointer; --vv-seg-min-width: 112px; --vv-seg-padding: 12px; --vv-seg-font-size: 13px; --vv-seg-weight: 400; --vv-seg-shadow: 0 1px 2px rgba(var(--vv-ink-rgb), 0.16); }
    p { margin: 6px 0 0; }
  `,
})
export class Choice {
  readonly label = input.required<string>();
  readonly options = input.required<readonly Segment[]>();
  readonly value = input.required<string>();
  readonly note = input('');
  readonly chosen = output<string>();

  protected pick(id: string): void {
    if (id !== this.value()) this.chosen.emit(id);
  }
}
