import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { addToRoot as copy } from '../../../copy/add-to-root';
import type { AdditionField, AdditionRoot } from '../../../engine/bindings';

/** What the chosen way of keeping asks: which field, or who learns it and how surely. */
@Component({
  selector: 'vv-keep-options',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiOption, KiSelect],
  template: `
    @if (kind() === 'field') {
      <ki-select class="vv-quiet-select" [label]="copy.fieldLabel" size="sm" [value]="field()" (change)="field.set(read($event))">
        @for (row of fields(); track row.key) {
          <ki-option [value]="row.key">{{ row.label }}</ki-option>
        }
      </ki-select>
    } @else {
      <ki-select class="vv-quiet-select" [label]="copy.who" size="sm" [value]="who()" (change)="who.set(read($event))">
        @for (knower of knowers(); track knower.id) {
          <ki-option [value]="knower.id">{{ knower.name }}</ki-option>
        }
      </ki-select>
      <ki-select class="vv-quiet-select" [label]="copy.certainty" size="sm" [value]="suspects() ? 'suspects' : 'knows'" (change)="suspects.set(read($event) === 'suspects')">
        <ki-option value="knows">{{ copy.knows }}</ki-option>
        <ki-option value="suspects">{{ copy.suspects }}</ki-option>
      </ki-select>
    }
  `,
  styles: ':host { display: flex; gap: 8px; padding-left: 26px; } ki-select { flex: 1; min-width: 0; }',
})
export class KeepOptions {
  readonly kind = input.required<'field' | 'learns'>();
  readonly fields = input.required<readonly AdditionField[]>();
  readonly knowers = input.required<readonly AdditionRoot[]>();
  readonly field = model.required<string>();
  readonly who = model.required<string>();
  readonly suspects = model.required<boolean>();
  protected readonly copy = copy;

  protected read(event: Event): string {
    return (event.target as HTMLInputElement).value;
  }
}
