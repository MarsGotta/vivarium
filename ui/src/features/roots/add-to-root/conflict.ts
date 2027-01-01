import { ChangeDetectionStrategy, Component, computed, input, model, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { addToRoot as copy } from '../../../copy/add-to-root';
import { fill } from '../../../copy/es';
import { Focus } from './focus';
import type { Resolution } from '../../../engine/bindings';
import { Waits } from '../../../shared/waits';
import { OneStop } from '../../../shared/one-stop';

export type Answer = Resolution | 'comment';

/** The sheet says something else: the two values side by side and three choices. Nothing is written over without asking. */
@Component({
  selector: 'vv-conflict-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Focus, KiButton, OneStop, Waits],
  template: `
    <div class="vv-ar-b">
      <strong>{{ title() }}</strong>
      <dl>
        <dt>{{ copy.inSheet }}</dt><dd>{{ inSheet() }}</dd>
        <dt>{{ copy.inText }}</dt><dd>{{ inText() }}</dd>
      </dl>
      <div role="radiogroup" vvOneStop [attr.aria-label]="title()">
        @for (one of answers(); track one.value; let first = $first) {
          <button type="button" class="vv-ar-r" role="radio" [vvFocus]="first"
            [attr.aria-checked]="answer() === one.value" [attr.data-on]="answer() === one.value ? '' : null" (click)="answer.set(one.value)">
            <i></i><span>{{ one.label }}@if (one.help) {<small>{{ one.help }}</small>}</span>
          </button>
        }
      </div>
    </div>
    <div class="vv-ar-f">
      <ki-button variant="primary" size="sm" [waits]="busy()" (click)="next.emit()">{{ copy.next }}</ki-button>
      <ki-button variant="quaternary" size="sm" (click)="closed.emit()">{{ copy.cancel }}</ki-button>
    </div>
  `,
  styleUrl: './conflict.css',
})
export class ConflictStep {
  readonly field = input.required<string>();
  readonly inSheet = input('');
  readonly inText = input('');
  readonly answers = input.required<readonly { value: Answer; label: string; help: string }[]>();
  readonly answer = model.required<Answer>();
  readonly busy = input(false);
  readonly next = output<void>();
  readonly closed = output<void>();
  protected readonly copy = copy;
  protected readonly title = computed(() => fill(copy.taken, { field: this.field() }));
}
