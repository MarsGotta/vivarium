import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiAlert, KiBadge, KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ReviewStore } from '../../state/review.store';

@Component({
  selector: 'vv-review-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiBadge, KiButton],
  templateUrl: './review-notice.html',
  styles: `
    :host { display: contents; }
    .notice { display: flex; flex-direction: column; gap: var(--vv-s3); }
    .lens-summary { display: flex; flex-wrap: wrap; gap: var(--vv-r-sm); }
  `,
})
export class ReviewNotice {
  protected readonly review = inject(ReviewStore);
  protected readonly fill = fill;
  protected readonly reviewCopy = es.review;
}
