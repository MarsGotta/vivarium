import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import type { BranchView } from '../../../engine/bindings';
import { OutputsDialog } from './outputs-dialog';
import { PublishDialog } from './publish-dialog';

/** The question laid over the writing about a part's publication: mark it as published, or save its outputs. */
@Component({
  selector: 'vv-publication-dialogs',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [OutputsDialog, PublishDialog],
  template: `@if (outputsOnly()) {
    <vv-outputs-dialog [workId]="workId()" [branch]="branch()" (closed)="closed.emit()" />
  } @else {
    <vv-publish-dialog [workId]="workId()" [branch]="branch()" (closed)="closed.emit()" (published)="published.emit()" (review)="review.emit()" />
  }`,
})
export class PublicationDialogs {
  readonly workId = input.required<string>();
  readonly branch = input.required<BranchView>();
  readonly outputsOnly = input(false);
  readonly closed = output<void>();
  readonly published = output<void>();
  readonly review = output<void>();
}
