import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { KiButton, KiDialog, KiRadio, KiRadioGroup } from '@kimen/angular';
import { es } from '../../../copy/es';

/** A value moved to where another already holds from: she says which stays. */
@Component({
  selector: 'vv-since-clash',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiRadio, KiRadioGroup],
  template: `
    <ki-dialog open [heading]="title()" (ki-close)="cancelled.emit()">
      <p>{{ now() }}</p>
      <ki-radio-group [label]="copy.whenFrom" [value]="choice()" (change)="picked($event)">
        <ki-radio value="change">{{ copy.changeThat }}</ki-radio>
        <ki-radio value="other">{{ other() }}</ki-radio>
      </ki-radio-group>
      <ki-button slot="footer" variant="primary" size="sm" (click)="carried.emit(choice() === 'change')">{{ copy.carryOn }}</ki-button>
      <ki-button slot="footer" variant="quaternary" size="sm" (click)="cancelled.emit()">{{ copy.cancel }}</ki-button>
    </ki-dialog>
  `,
  styles: `
    ki-dialog::part(heading), ki-dialog::part(body) { justify-content: flex-start; text-align: start; }
    ki-dialog::part(footer) { text-align: start; background: var(--vv-sunk); border-block-start: 1px solid var(--vv-line); }
    ki-button:first-of-type { margin-inline-start: 0; }
  `,
})
export class SinceClash {
  readonly title = input.required<string>();
  readonly now = input.required<string>();
  readonly other = input.required<string>();
  readonly cancelled = output<void>();
  /** Whether that value is the one to change. */
  readonly carried = output<boolean>();
  protected readonly copy = es.rootPage.since;
  protected readonly choice = signal<'change' | 'other'>('change');

  protected picked(event: Event): void {
    const value = (event.target as HTMLElement & { value?: string }).value;
    if (value === 'change' || value === 'other') this.choice.set(value);
  }
}
