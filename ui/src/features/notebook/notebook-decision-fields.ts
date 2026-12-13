import { ChangeDetectionStrategy, Component, model } from '@angular/core';
import { KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../copy/es';

/** The states a decision the author keeps can be in: the engine reads «retirada» as no longer watched. */
const STATES = ['decidida', 'retirada'] as const;

/** What only a decision says: its state, what holds now, what it replaced and who decided it. */
@Component({
  selector: 'vv-notebook-decision-fields',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiOption, KiSelect],
  template: `
    <dt>{{ copy.state }}</dt>
    <dd>
      <ki-select [label]="copy.state" size="sm" [value]="state()" (change)="state.set(read($event))">
        <ki-option value="">{{ copy.stateUnset }}</ki-option>
        @for (option of states; track option) {
          <ki-option [value]="option">{{ option === 'retirada' ? copy.retired : copy.decided }}</ki-option>
        }
      </ki-select>
    </dd>
    <dt>{{ copy.now }}</dt>
    <dd><textarea rows="1" [attr.aria-label]="copy.now" [value]="now()" (input)="now.set(read($event))" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea></dd>
    <dt>{{ copy.replaces }}</dt>
    <dd><textarea rows="1" [attr.aria-label]="copy.replaces" [value]="replaces()" (input)="replaces.set(read($event))" spellcheck="false" autocorrect="off" autocapitalize="off"></textarea></dd>
    <dt>{{ copy.decidedBy }}</dt>
    <dd><input [attr.aria-label]="copy.decidedBy" [value]="decidedBy()" (input)="decidedBy.set(read($event))" spellcheck="false" autocorrect="off" autocapitalize="off" /></dd>
  `,
  styleUrl: './notebook-fields.css',
})
export class NotebookDecisionFields {
  readonly state = model('');
  readonly now = model('');
  readonly replaces = model('');
  readonly decidedBy = model('');
  protected readonly copy = es.notebook.entry;
  protected readonly states = STATES;

  protected read(event: Event): string {
    return (event.currentTarget as HTMLInputElement).value;
  }
}
