import { ChangeDetectionStrategy, Component, booleanAttribute, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { discoveries as copy } from '../../../copy/discoveries';
import { Waits } from '../../../shared/waits';

/** What a comment about someone who speaks too soon offers (board «Alguien habla de más»). */
@Component({
  selector: 'vv-comment-found',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    <ki-button variant="secondary" [size]="size()" (click)="see.emit()">{{ copy.scene.see }}</ki-button>
    <ki-button variant="quaternary" [size]="size()" [disabled]="waiting()" [waits]="busy()" (click)="fine.emit()">{{ copy.fine }}</ki-button>
  `,
  host: { style: 'display: contents' },
})
export class CommentFound {
  readonly size = input.required<'xs' | 'sm'>();
  readonly waiting = input(false, { transform: booleanAttribute });
  readonly busy = input(false, { transform: booleanAttribute });
  readonly see = output<void>();
  readonly fine = output<void>();
  protected readonly copy = copy;
}
