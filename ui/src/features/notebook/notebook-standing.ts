import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { KiBadge } from '@kimen/angular';
import type { Standing } from '../../rules/notebook/notebook';

/** Where a decision stands, in a word: «Por llevar al texto» is a badge, the others are said quietly. */
@Component({
  selector: 'vv-notebook-standing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge],
  template: `
    @if (standing() === 'pending') {
      <ki-badge size="xs" tone="info" data-standing="pending">{{ label() }}</ki-badge>
    } @else if (standing()) {
      <span class="vv-meta standing" [attr.data-standing]="standing()">{{ label() }}</span>
    } @else {
      <ki-badge size="xs" [tone]="retired() ? 'neutral' : 'success'">{{ label() }}</ki-badge>
    }
  `,
  styles: ':host { flex: none; }',
})
export class NotebookStanding {
  readonly label = input.required<string>();
  /** The decision's standing; none for an entry that is not a decision. */
  readonly standing = input<Standing | null>(null);
  readonly retired = input(false);
}
