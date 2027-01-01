import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';

/** The native date field with the look of the small field, as EstadosOficio draws it: `ki-input` takes no date type. */
@Component({
  selector: 'vv-date-field',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <label>
      <span>{{ label() }}</span>
      <input #field type="date" [value]="value()" [readOnly]="readOnly()" (input)="value.set(field.value)" />
    </label>
  `,
  styles: `
    :host, label {
      display: flex;
      flex-direction: column;
      gap: var(--ki-input-label-gap);
    }

    span {
      padding-inline: var(--ki-input-label-padding-inline);
      font-size: var(--ki-input-sm-label-font-size);
      line-height: var(--ki-input-sm-label-line-height);
      font-weight: var(--ki-input-label-font-weight);
      color: var(--ki-input-rest-label-fg);
    }

    input {
      box-sizing: border-box;
      min-height: var(--ki-input-sm-height);
      color-scheme: inherit;
      padding: 0 calc(var(--ki-input-sm-padding-inline) + var(--ki-input-sm-text-padding-inline));
      border: 1px solid var(--ki-input-rest-border);
      border-radius: var(--ki-input-sm-outlined-radius);
      background: var(--ki-input-rest-bg);
      color: var(--ki-input-rest-fg);
      font: inherit;
      font-size: var(--ki-input-sm-font-size);
      font-weight: var(--ki-input-font-weight);
      line-height: var(--ki-input-sm-line-height);
    }
  `,
})
export class DateField {
  readonly label = input.required<string>();
  readonly value = model.required<string>();
  readonly readOnly = input(false);
}
