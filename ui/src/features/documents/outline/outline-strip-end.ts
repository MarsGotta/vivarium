import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';

/** What adds a text after the last one: a «+» in a story's strip, a card with the level's name in the Índice of another species. */
@Component({
  selector: 'vv-outline-strip-end',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    @if (index()) {
      <span class="de-gap"></span>
      <button type="button" class="vv-plain de-new" [attr.aria-label]="label()" (click)="add.emit()"><ki-icon name="plus" aria-hidden="true" />{{ noun() }}</button>
    } @else {
      <button type="button" class="vv-plain de-mas" [attr.aria-label]="label()" [attr.title]="label()" (click)="add.emit()"><ki-icon name="plus" aria-hidden="true" /></button>
    }
  `,
  styles: `:host { display: contents; }`,
})
export class OutlineStripEnd {
  readonly index = input(false);
  readonly label = input.required<string>();
  readonly noun = input.required<string>();
  readonly add = output<void>();
}
