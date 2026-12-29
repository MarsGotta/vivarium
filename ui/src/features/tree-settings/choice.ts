import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';

/** Two ways, one of them pressed, with the line that says what it does. */
@Component({
  selector: 'vv-choice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <div class="seg" role="group" [attr.aria-label]="label()">
      @for (option of options(); track option.id) {
        <button type="button" [attr.aria-pressed]="value() === option.id" (click)="pick(option.id)">{{ option.label }}</button>
      }
    </div>
    @if (note()) { <p class="vv-meta">{{ note() }}</p> }
  `,
  styles: `
    :host { display: block; }
    .seg { display: inline-flex; gap: 2px; padding: 2px; border-radius: 9px; background: var(--vv-sunk-2); }
    button { min-width: 112px; min-height: 28px; padding: 0 12px; border: 0; border-radius: 7px; background: transparent; color: var(--vv-ink-2); font: inherit; font-size: 13px; cursor: pointer; }
    button[aria-pressed='true'] { background: var(--vv-raised); color: var(--vv-ink); box-shadow: 0 1px 2px rgba(var(--vv-ink-rgb), 0.16); }
    button:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: 1px; }
    p { margin: 6px 0 0; }
  `,
})
export class Choice {
  readonly label = input.required<string>();
  readonly options = input.required<readonly { readonly id: string; readonly label: string }[]>();
  readonly value = input.required<string>();
  readonly note = input('');
  readonly chosen = output<string>();

  protected pick(id: string): void {
    if (id !== this.value()) this.chosen.emit(id);
  }
}
